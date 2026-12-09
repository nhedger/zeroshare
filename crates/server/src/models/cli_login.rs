use laravel::model::model;
use laravel::time::Timestamp;

/// The command-line client waiting to be approved from a browser. It holds the token it will
/// sign in with; only the token's hash is kept here, and becomes an API token once approved.
#[model]
pub struct CliLogin {
    pub id: u64,
    pub code: String,
    pub token_hash: String,
    pub name: String,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
