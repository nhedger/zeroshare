use laravel::model::model;
use laravel::time::Timestamp;

/// Encrypted bytes `start..end` of a share, given to one visit, which isn't charged for them again.
#[model]
pub struct ShareGrant {
    pub id: u64,
    pub share_id: u64,
    pub visit: String,
    pub start: i64,
    pub end: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
