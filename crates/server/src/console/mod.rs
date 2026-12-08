use laravel::schedule::{self, Schedule};

use crate::shares;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .call(shares::prune)
        .name("prune-shares")
        .every_five_minutes()
        .without_overlapping();
}
