use laravel::model::model;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReportCategory {
    ChildSexualAbuse,
    Malware,
    Phishing,
    Copyright,
    Harassment,
    Other,
}

/// Who files a copyright report: only the rights holder, or someone acting for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ClaimantRole {
    RightsHolder,
    Representative,
}

/// Someone's report of a share, with its full link so that admins can see what's reported.
/// Resolving it clears the link and what the reporter wrote.
#[model]
pub struct Report {
    pub id: u64,
    pub share_id: u64,
    pub category: ReportCategory,
    pub link: Option<String>,
    pub passphrase: Option<String>,
    pub description: Option<String>,
    pub reporter_email: Option<String>,
    pub claimant_role: Option<ClaimantRole>,
    pub rights_holder: Option<String>,
    pub work: Option<String>,
    pub sender_email: Option<String>,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
