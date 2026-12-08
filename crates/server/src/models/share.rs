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
    pub id: String,
    pub status: ShareStatus,
    pub manifest: String,
    pub size: i64,
    #[serde(skip)]
    pub upload_id: String,
    #[serde(skip)]
    pub access_hash: String,
    #[serde(skip)]
    pub owner_hash: String,
    pub max_downloads: Option<i64>,
    #[default]
    pub downloads: i64,
    pub expires_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Share {
    pub fn object_key(&self) -> String {
        object_key(&self.id)
    }

    pub fn is_available(&self) -> bool {
        self.status == ShareStatus::Ready && !self.is_expired() && self.downloads_left() != Some(0)
    }

    pub fn is_expired(&self) -> bool {
        self.expires_at <= laravel::now().timestamp()
    }

    pub fn downloads_left(&self) -> Option<i64> {
        self.max_downloads.map(|max| (max - self.downloads).max(0))
    }
}

pub fn object_key(id: &str) -> String {
    format!("shares/{id}")
}
