use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ShareStatus {
    Uploading,
    Ready,
}

#[model]
pub struct Share {
    pub id: u64,
    pub status: ShareStatus,
    pub manifest: String,
    pub size: i64,
    #[serde(skip)]
    pub object_key: String,
    #[serde(skip)]
    pub upload_id: String,
    #[serde(skip)]
    pub access_hash: String,
    #[serde(skip)]
    pub owner_hash: String,
    pub dropbox_id: Option<u64>,
    pub user_id: Option<u64>,
    pub sealed_secret: Option<String>,
    pub max_downloads: Option<i64>,
    /// Given by a signed-in sender to find the share in their history. Not encrypted.
    pub title: Option<String>,
    /// When the sender cleared it from their history.
    pub cleared_at: Option<Timestamp>,
    /// When an admin held it after a report: it can't be downloaded, and isn't deleted.
    pub held_at: Option<Timestamp>,
    /// Encrypted bytes handed out, counted once per visit.
    #[default]
    pub downloaded_bytes: i64,
    /// Encrypted bytes that may still be handed out: `max_downloads` times the size, at first.
    pub bytes_left: Option<i64>,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Share {
    pub fn is_available(&self) -> bool {
        self.status == ShareStatus::Ready && self.held_at.is_none() && !self.is_expired() && self.bytes_left != Some(0)
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at <= laravel::now().timestamp()
    }

    /// Whole downloads left, or `None` for no limit.
    pub fn downloads_left(&self) -> Option<i64> {
        self.bytes_left.map(|bytes| bytes / self.size.max(1))
    }

    /// How many times over the content has been downloaded, to one decimal, such as 1.5 after one
    /// whole download and then half of it.
    pub fn downloads(&self) -> f64 {
        #[expect(clippy::cast_precision_loss, reason = "sizes stay far below 2^53")]
        let downloads = self.downloaded_bytes as f64 / self.size.max(1) as f64;
        (downloads * 10.0).round() / 10.0
    }
}
