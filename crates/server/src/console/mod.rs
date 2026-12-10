mod admins;
mod allow_web_uploads;

use laravel::schedule::{self, Schedule};

use crate::{cli_logins, dropboxes, shares, sign_in, stats};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // Shares stop working on time without this. Running it more often would keep serverless databases awake...
    schedule
        .call(shares::prune)
        .name("prune-shares")
        .hourly()
        .without_overlapping();

    schedule
        .call(dropboxes::prune)
        .name("prune-dropboxes")
        .hourly()
        .without_overlapping();

    schedule
        .call(sign_in::prune)
        .name("prune-sign-in-links")
        .hourly()
        .without_overlapping();

    schedule
        .call(cli_logins::prune)
        .name("prune-cli-logins")
        .hourly()
        .without_overlapping();

    // The admin overview's storage chart keeps the last count of each day.
    schedule
        .call(stats::count_storage)
        .name("count-storage")
        .hourly()
        .without_overlapping();
}
