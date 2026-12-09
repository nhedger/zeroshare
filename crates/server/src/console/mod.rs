mod allow_web_uploads;

use laravel::schedule::{self, Schedule};

use crate::{dropboxes, shares};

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
}
