use laravel::inertia::{self, Page, props};
use serde_json::{Value, json};

use crate::models::{Report, Share, User, share_id};

const RESOLVED_SHOWN: u64 = 50;

/// Open reports, oldest first, then the latest resolved ones, whose links were cleared.
pub async fn index() -> laravel::Result<Page> {
    let open = Report::query()
        .filter(Report::resolved_at.is_null())
        .order_by(Report::id)
        .get()
        .await?;
    let resolved = Report::query()
        .filter(Report::resolved_at.is_not_null())
        .order_by(Report::resolved_at.desc())
        .limit(RESOLVED_SHOWN)
        .get()
        .await?;

    let mut reports = Vec::new();
    for report in open.into_iter().chain(resolved) {
        reports.push(summary(report).await?);
    }
    Ok(inertia::render("admin/Reports", props! { reports }))
}

async fn summary(report: Report) -> laravel::Result<Value> {
    let share = Share::find(report.share_id).await?;
    let sender = match share.as_ref().and_then(|share| share.user_id) {
        Some(id) => User::find(id).await?,
        None => None,
    };
    let share = share
        .map(|share| -> laravel::Result<Value> {
            Ok(json!({
                "id": share_id::encode(share.id)?,
                "title": share.title,
                "size": share.size,
                "downloads": share.downloads(),
                "maxDownloads": share.max_downloads,
                "available": share.is_available(),
                "heldAt": share.held_at.map(|at| at.to_string()),
                "expiresAt": share.expires_at.to_string(),
                "createdAt": share.created_at.to_string(),
            }))
        })
        .transpose()?;

    Ok(json!({
        "id": report.id,
        "category": report.category,
        "link": report.link,
        "passphrase": report.passphrase,
        "description": report.description,
        "reporterEmail": report.reporter_email,
        "claimantRole": report.claimant_role,
        "rightsHolder": report.rights_holder,
        "work": report.work,
        "senderEmail": report.sender_email,
        "sender": sender.map(|user| json!({
            "id": user.id,
            "email": user.email,
            "isAdmin": user.is_admin,
            "suspended": user.suspended_at.is_some(),
        })),
        "share": share,
        "createdAt": report.created_at.to_string(),
        "resolvedAt": report.resolved_at.map(|at| at.to_string()),
    }))
}
