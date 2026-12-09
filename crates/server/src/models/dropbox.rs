use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Dropbox {
    pub id: u64,
    pub public_key: String,
    #[serde(skip)]
    pub upload_hash: String,
    #[serde(skip)]
    pub owner_hash: String,
    #[serde(skip)]
    pub email: Option<String>,
    /// The language to email the owner in.
    #[serde(skip)]
    pub locale: String,
    pub user_id: Option<u64>,
    /// Given by a signed-in owner to find the dropbox in their account. Not encrypted.
    pub title: Option<String>,
    pub notified_at: Option<Timestamp>,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Dropbox {
    pub fn is_expired(&self) -> bool {
        self.expires_at <= laravel::now().timestamp()
    }
}
