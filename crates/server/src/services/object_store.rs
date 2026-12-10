use std::time::Duration;

use aws_config::{BehaviorVersion, Region};
use aws_sdk_s3::Client;
use aws_sdk_s3::config::{Credentials, RequestChecksumCalculation};
use aws_sdk_s3::error::ProvideErrorMetadata;
use aws_sdk_s3::presigning::PresigningConfig;
use aws_sdk_s3::types::{CompletedMultipartUpload, CompletedPart, CorsConfiguration, CorsRule};
use aws_smithy_http_client::tls::{Provider, rustls_provider::CryptoMode};
use laravel::config::filesystems::{DiskConfig, Filesystems, S3Disk};
use url::Url;
use zeroshare_protocol::UploadedPart;

/// The bucket that holds encrypted content.
///
/// Laravel's storage disks can't presign multipart uploads, so this talks to the same disk's
/// bucket through the AWS SDK.
pub struct ObjectStore {
    client: Client,
    bucket: String,
    origin: String,
}

impl ObjectStore {
    pub async fn from_config(filesystems: &Filesystems) -> laravel::Result<Self> {
        match filesystems.disks.get(&filesystems.default) {
            Some(DiskConfig::S3(disk)) if !disk.bucket.is_empty() => Self::connect(disk).await,
            Some(DiskConfig::LaravelCloud(disk)) => {
                let disk = S3Disk {
                    bucket: disk.bucket.clone(),
                    region: disk.region.clone(),
                    endpoint: Some(disk.endpoint.clone()),
                    path_style: false,
                    credentials: Some(disk.credentials.clone()),
                    public_url: None,
                };
                Self::connect(&disk).await
            }
            _ => Err(laravel::Error::msg(
                "the default disk must be an S3 bucket; set FILESYSTEM_DISK=s3 and AWS_BUCKET",
            )),
        }
    }

    async fn connect(disk: &S3Disk) -> laravel::Result<Self> {
        let http_client = aws_smithy_http_client::Builder::new()
            .tls_provider(Provider::Rustls(CryptoMode::Ring))
            .build_https();
        let mut config = aws_config::defaults(BehaviorVersion::latest())
            .http_client(http_client)
            .region(Region::new(disk.region.clone()));
        if let Some(credentials) = &disk.credentials {
            config = config.credentials_provider(Credentials::new(
                &credentials.access_key,
                &credentials.secret_key,
                credentials.session_token.clone(),
                None,
                "zeroshare",
            ));
        }
        let mut config = aws_sdk_s3::config::Builder::from(&config.load().await)
            .force_path_style(disk.path_style)
            // The default signs a checksum of an empty body into presigned part URLs...
            .request_checksum_calculation(RequestChecksumCalculation::WhenRequired);
        if let Some(endpoint) = &disk.endpoint {
            config = config.endpoint_url(endpoint);
        }

        let mut store = Self {
            client: Client::from_conf(config.build()),
            bucket: disk.bucket.clone(),
            origin: String::new(),
        };
        // Only the SDK knows whether the bucket is in the host or the path...
        let url = store.download_url("origin", Duration::from_secs(1)).await?;
        store.origin = Url::parse(&url)?.origin().ascii_serialization();

        Ok(store)
    }

    /// Returns the origin of presigned URLs, such as `https://bucket.s3.eu-west-1.amazonaws.com`.
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// Replaces the bucket's CORS rules with one that lets browsers on `origin` transfer parts.
    pub async fn allow_origin(&self, origin: &str) -> laravel::Result<()> {
        let rule = CorsRule::builder()
            .allowed_origins(origin)
            .allowed_methods("GET")
            .allowed_methods("PUT")
            .allowed_headers("*")
            .expose_headers("ETag")
            .max_age_seconds(3600)
            .build()?;

        self.client
            .put_bucket_cors()
            .bucket(&self.bucket)
            .cors_configuration(CorsConfiguration::builder().cors_rules(rule).build()?)
            .send()
            .await?;

        Ok(())
    }

    pub async fn start_upload(&self, key: &str) -> laravel::Result<String> {
        let upload = self
            .client
            .create_multipart_upload()
            .bucket(&self.bucket)
            .key(key)
            .content_type("application/octet-stream")
            .send()
            .await?;

        upload
            .upload_id
            .ok_or_else(|| laravel::Error::msg("the bucket returned no upload ID"))
    }

    /// Signs a part upload for exactly `length` bytes, so a client can't store more than it declared.
    pub async fn part_url(
        &self,
        key: &str,
        upload_id: &str,
        number: i32,
        length: i64,
        lifetime: Duration,
    ) -> laravel::Result<String> {
        let request = self
            .client
            .upload_part()
            .bucket(&self.bucket)
            .key(key)
            .upload_id(upload_id)
            .part_number(number)
            .content_length(length)
            .presigned(PresigningConfig::expires_in(lifetime)?)
            .await?;

        Ok(request.uri().to_owned())
    }

    pub async fn complete_upload(&self, key: &str, upload_id: &str, parts: Vec<UploadedPart>) -> laravel::Result<()> {
        let parts = parts
            .into_iter()
            .map(|part| {
                Ok(CompletedPart::builder()
                    .part_number(i32::try_from(part.number)?)
                    .e_tag(part.etag)
                    .build())
            })
            .collect::<laravel::Result<Vec<_>>>()?;
        let upload = CompletedMultipartUpload::builder().set_parts(Some(parts)).build();

        self.client
            .complete_multipart_upload()
            .bucket(&self.bucket)
            .key(key)
            .upload_id(upload_id)
            .multipart_upload(upload)
            .send()
            .await?;

        Ok(())
    }

    /// Returns the object's size, or `None` when there's no such object.
    pub async fn size(&self, key: &str) -> laravel::Result<Option<i64>> {
        match self.client.head_object().bucket(&self.bucket).key(key).send().await {
            Ok(object) => Ok(object.content_length),
            Err(error) if error.as_service_error().is_some_and(|error| error.is_not_found()) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    pub async fn download_url(&self, key: &str, lifetime: Duration) -> laravel::Result<String> {
        let request = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(key)
            .presigned(PresigningConfig::expires_in(lifetime)?)
            .await?;

        Ok(request.uri().to_owned())
    }

    /// Signs the `Range` header into the URL, so it only fetches bytes `start..end`.
    pub async fn range_url(&self, key: &str, start: u64, end: u64, lifetime: Duration) -> laravel::Result<String> {
        let request = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(key)
            .range(format!("bytes={start}-{}", end - 1))
            .presigned(PresigningConfig::expires_in(lifetime)?)
            .await?;

        Ok(request.uri().to_owned())
    }

    /// Removes the object and any unfinished upload. Succeeds when they're already gone.
    pub async fn delete(&self, key: &str, upload_id: &str) -> laravel::Result<()> {
        self.abort_upload(key, upload_id).await?;
        self.client.delete_object().bucket(&self.bucket).key(key).send().await?;

        Ok(())
    }

    /// Discards an unfinished upload, leaving any object with the same key alone.
    pub async fn abort_upload(&self, key: &str, upload_id: &str) -> laravel::Result<()> {
        let aborted = self
            .client
            .abort_multipart_upload()
            .bucket(&self.bucket)
            .key(key)
            .upload_id(upload_id)
            .send()
            .await;

        match aborted {
            Err(error) if error.code() != Some("NoSuchUpload") => Err(error.into()),
            _ => Ok(()),
        }
    }
}
