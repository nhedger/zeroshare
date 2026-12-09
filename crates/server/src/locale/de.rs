use super::Text;

pub const TEXT: Text = Text {
    page_expired: "Die Seite ist abgelaufen. Bitte versuchen Sie es erneut.",

    address_not_allowed: "Dieser Server akzeptiert keine Konten für diese Adresse.",
    too_many_links: "Wir haben dieser Adresse bereits mehrere Links gesendet. Verwenden Sie einen davon oder versuchen Sie es später erneut.",
    address_no_longer_allowed: "Dieser Server akzeptiert keine Konten mehr für diese Adresse.",
    wrong_code: "Dieser Code ist falsch oder abgelaufen. Prüfen Sie die E-Mail oder fordern Sie einen neuen an.",
    link_expired: "Dieser Anmeldelink ist abgelaufen oder wurde bereits verwendet. Fordern Sie einen neuen an.",
    account_no_longer_allowed: "Dieser Server akzeptiert keine Konten mehr für {email}.",
    account_not_allowed: "Dieser Server akzeptiert keine Konten für {email}.",
    email_unconfirmed: "{provider} hat Ihre E-Mail-Adresse nicht bestätigt, daher können Sie sich hier nicht damit anmelden.",
    claim_missing: "Ihr {provider}-Konto darf sich hier nicht anmelden. Wenden Sie sich an den Betreiber dieses Servers, wenn Sie meinen, dass es das sollte.",

    name_saved: "Ihr Name ist gespeichert.",
    confirm_with_email: "Geben Sie zur Bestätigung genau Ihre E-Mail-Adresse ein.",
    account_deleted: "Ihr Konto und alles, was es gesendet hat, sind gelöscht.",
    token_revoked: "Das Token ist widerrufen.",
    cli_code_invalid: "Dieser Code wartet nicht auf Freigabe oder ist abgelaufen. Führen Sie zs login erneut aus.",
    share_deleted: "Die Freigabe ist gelöscht.",
    dropbox_deleted: "Die Dropbox und ihr gesamter Inhalt sind gelöscht.",

    sign_in_subject: "Bei {site} anmelden",
    sign_in_intro: "Öffnen Sie diesen Link, um sich anzumelden. Er funktioniert einmal, {minutes} Minuten lang.",
    sign_in_button: "Bei {site} anmelden",
    sign_in_code: "Oder geben Sie diesen Code auf der Seite ein, auf der Sie ihn angefordert haben:",
    sign_in_ignore: "Wenn Sie keine Anmeldung angefordert haben, können Sie diese E-Mail ignorieren. Ohne sie kann sich niemand anmelden.",

    files_subject: "Neue Dateien in Ihrer {site}-Dropbox",
    files_heading: "Jemand hat Ihnen Dateien gesendet",
    files_intro: "In einer Ihrer {site}-Dropboxen sind neue Dateien eingegangen. Sie sind verschlüsselt, öffnen Sie sie also mit dem Dropbox-Link, den Sie beim Erstellen aufbewahrt haben.",
    files_expiry: "Die Dropbox und ihr gesamter Inhalt werden am {date} gelöscht.",
    files_frequency: "Sie erhalten höchstens eine E-Mail pro Stunde und Dropbox. Wenn Sie keine Dropbox erstellt haben, können Sie diese E-Mail ignorieren.",

    months: [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ],
    date_time: "{day}. {month} {year} um {time} UTC",
};
