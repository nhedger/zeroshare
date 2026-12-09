/// Titles senders give their shares and dropboxes, to find them in their account. They aren't encrypted.
pub fn clean(title: Option<String>) -> Option<String> {
    title
        .map(|title| title.trim().to_owned())
        .filter(|title| !title.is_empty())
}
