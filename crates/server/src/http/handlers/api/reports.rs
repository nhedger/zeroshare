use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;

use crate::config::Accounts;
use crate::mail::ShareReported;
use crate::models::{ClaimantRole, Report, ReportCategory, Share, User, share_id};

#[laravel::input]
#[validate(anyone)]
pub struct NewReport {
    #[validate(required)]
    share: String,
    category: ReportCategory,
    /// The share's full link, key included. The abuse form checks that it opens the share.
    #[validate(required, max_length(2000))]
    link: String,
    #[validate(max_length(1000))]
    passphrase: Option<String>,
    #[validate(max_length(2000))]
    description: Option<String>,
    #[validate(email, max_length(254))]
    email: Option<String>,
    /// For copyright: who's reporting, whose rights, which work, and that they swear it's true.
    claimant_role: Option<ClaimantRole>,
    #[validate(max_length(254))]
    rights_holder: Option<String>,
    #[validate(max_length(2000))]
    work: Option<String>,
    declaration: Option<bool>,
}

/// Files someone's report of a share, and tells the operator, without what it says.
pub async fn store(Valid(input): Valid<NewReport>) -> laravel::Result<NoContent> {
    let id = share_id::decode(&input.share).or_abort(404)?;
    let has_key = input
        .link
        .split_once('#')
        .is_some_and(|(page, key)| page.ends_with(&format!("/s/{}", input.share)) && !key.is_empty());
    if !has_key {
        laravel::abort!(422, "The link must be the share's full link, including its key.");
    }
    let copyright = input.category == ReportCategory::Copyright;
    let filled = |text: &Option<String>| text.as_deref().is_some_and(|text| !text.trim().is_empty());
    let is_claim = input.claimant_role.is_some()
        && filled(&input.rights_holder)
        && filled(&input.work)
        && filled(&input.email)
        && input.declaration == Some(true);
    if copyright && !is_claim {
        laravel::abort!(
            422,
            "Copyright reports come from the rights holder or their representative, with the work, a contact address and a declaration."
        );
    }
    let share = Share::find(id).await?.or_abort(404)?;
    let sender = match share.user_id {
        Some(id) => User::find(id).await?,
        None => None,
    };

    create!(Report {
        share_id: share.id,
        category: input.category,
        link: Some(input.link),
        passphrase: input.passphrase.filter(|text| !text.is_empty()),
        description: input.description.filter(|text| !text.trim().is_empty()),
        reporter_email: input.email.filter(|email| !email.is_empty()),
        claimant_role: input.claimant_role.filter(|_| copyright),
        rights_holder: input.rights_holder.filter(|_| copyright),
        work: input.work.filter(|_| copyright),
        sender_email: sender.map(|user| user.email),
    })
    .await?;

    let config = laravel::config();
    if let Some(email) = config.section::<Accounts>().contact_email.as_deref() {
        laravel::mail::to(email).send_background(ShareReported::new().await?)?;
    }

    Ok(NoContent)
}
