use super::Text;

pub const TEXT: Text = Text {
    page_expired: "La pagina è scaduta. Riprova.",

    address_not_allowed: "Questo server non accetta account per questo indirizzo.",
    too_many_links: "Abbiamo già inviato diversi link a questo indirizzo. Usa uno di quelli o riprova più tardi.",
    address_no_longer_allowed: "Questo server non accetta più account per questo indirizzo.",
    wrong_code: "Il codice non è corretto o è scaduto. Controlla l’email o chiedine uno nuovo.",
    link_expired: "Questo link di accesso è scaduto o è già stato usato. Chiedine uno nuovo.",
    account_no_longer_allowed: "Questo server non accetta più account per {email}.",
    account_not_allowed: "Questo server non accetta account per {email}.",
    email_unconfirmed: "{provider} non ha confermato il tuo indirizzo email, quindi non puoi accedere qui con questo account.",
    claim_missing: "Il tuo account {provider} non è autorizzato ad accedere qui. Chiedi al gestore di questo server se pensi che dovrebbe esserlo.",

    name_saved: "Il tuo nome è stato salvato.",
    confirm_with_email: "Scrivi esattamente il tuo indirizzo email per confermare.",
    account_deleted: "Il tuo account e tutto ciò che ha inviato sono stati eliminati.",
    token_revoked: "Il token è stato revocato.",
    cli_code_invalid: "Quel codice non è in attesa di approvazione oppure è scaduto. Esegui di nuovo zs login.",
    share_deleted: "La condivisione è stata eliminata.",
    dropbox_deleted: "La casella di raccolta e tutto il suo contenuto sono stati eliminati.",

    sign_in_subject: "Accedi a {site}",
    sign_in_intro: "Apri questo link per accedere. Funziona una sola volta, per {minutes} minuti.",
    sign_in_button: "Accedi a {site}",
    sign_in_code: "Oppure inserisci questo codice nella pagina in cui l’hai richiesto:",
    sign_in_ignore: "Se non hai chiesto di accedere, puoi ignorare questa email. Nessuno può accedere senza di essa.",

    files_subject: "Nuovi file nella tua casella di raccolta {site}",
    files_heading: "Qualcuno ti ha inviato dei file",
    files_intro: "Sono arrivati nuovi file in una delle tue caselle di raccolta {site}. Sono cifrati, quindi aprili con il link della casella che hai conservato quando l’hai creata.",
    files_expiry: "La casella di raccolta e tutto il suo contenuto verranno eliminati il {date}.",
    files_frequency: "Ricevi al massimo un’email all’ora per casella di raccolta. Se non hai creato una casella di raccolta, puoi ignorare questa email.",

    months: [
        "gennaio",
        "febbraio",
        "marzo",
        "aprile",
        "maggio",
        "giugno",
        "luglio",
        "agosto",
        "settembre",
        "ottobre",
        "novembre",
        "dicembre",
    ],
    date_time: "{day} {month} {year} alle {time} UTC",
};
