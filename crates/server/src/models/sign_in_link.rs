use laravel::model::model;
use laravel::time::Timestamp;

/// An emailed link and code that sign someone in once. Only their hashes are kept.
#[model]
pub struct SignInLink {
    pub id: u64,
    pub email: String,
    pub token_hash: String,
    pub code_hash: String,
    pub attempts: i16,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
