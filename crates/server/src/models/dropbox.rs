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
    /// When the owner confirmed the address. Notes only go to confirmed addresses.
    #[serde(skip)]
    pub email_confirmed_at: Option<Timestamp>,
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
    /// The address to tell of arrivals, once it's confirmed.
    pub fn notification_email(&self) -> Option<&str> {
        self.email_confirmed_at.and(self.email.as_deref())
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at <= laravel::now().timestamp()
    }
}
