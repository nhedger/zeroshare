use super::Text;

pub const TEXT: Text = Text {
    page_expired: "The page expired. Try again.",

    address_not_allowed: "This server doesn't accept accounts for that address.",
    too_many_links: "We've sent this address several links already. Use one of those, or try again later.",
    address_no_longer_allowed: "This server no longer accepts accounts for that address.",
    wrong_code: "That code isn't right, or it has expired. Check the email, or ask for a new one.",
    link_expired: "That sign-in link has expired or was already used. Ask for a new one.",
    account_no_longer_allowed: "This server no longer accepts accounts for {email}.",
    account_not_allowed: "This server doesn't accept accounts for {email}.",
    email_unconfirmed: "{provider} didn't confirm your email address, so it can't sign you in here.",
    claim_missing: "Your {provider} account isn't allowed to sign in here. Ask this server's operator if you think it should be.",

    name_saved: "Your name is saved.",
    confirm_with_email: "Type your email address exactly to confirm.",
    account_deleted: "Your account and everything it sent are deleted.",
    token_revoked: "The token is revoked.",
    cli_code_invalid: "That code isn't waiting for approval, or it has expired. Run zs login again.",
    share_deleted: "The share is deleted.",
    dropbox_deleted: "The dropbox and everything in it are deleted.",

    sign_in_subject: "Sign in to {site}",
    sign_in_intro: "Open this link to sign in. It works once, for {minutes} minutes.",
    sign_in_button: "Sign in to {site}",
    sign_in_code: "Or enter this code on the page where you asked for it:",
    sign_in_ignore: "If you didn't ask to sign in, you can ignore this email. Nobody can sign in without it.",

    files_subject: "New files in your {site} dropbox",
    files_heading: "Someone sent you files",
    files_intro: "New files arrived in one of your {site} dropboxes. They're encrypted, so open them with the dropbox link you kept when you created it.",
    files_expiry: "The dropbox and everything in it are deleted on {date}.",
    files_frequency: "You get at most one email an hour per dropbox. If you didn't create a dropbox, you can ignore this email.",

    months: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    date_time: "{day} {month} {year} at {time} UTC",
};
