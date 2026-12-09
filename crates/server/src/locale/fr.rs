use super::Text;

pub const TEXT: Text = Text {
    page_expired: "La page a expiré. Réessayez.",

    address_not_allowed: "Ce serveur n’accepte pas de compte pour cette adresse.",
    too_many_links: "Nous avons déjà envoyé plusieurs liens à cette adresse. Utilisez l’un d’eux, ou réessayez plus tard.",
    address_no_longer_allowed: "Ce serveur n’accepte plus de compte pour cette adresse.",
    wrong_code: "Ce code est incorrect ou a expiré. Vérifiez l’e-mail, ou demandez-en un nouveau.",
    link_expired: "Ce lien de connexion a expiré ou a déjà été utilisé. Demandez-en un nouveau.",
    account_no_longer_allowed: "Ce serveur n’accepte plus de compte pour {email}.",
    account_not_allowed: "Ce serveur n’accepte pas de compte pour {email}.",
    email_unconfirmed: "{provider} n’a pas confirmé votre adresse e-mail, vous ne pouvez donc pas vous connecter ici avec.",
    claim_missing: "Votre compte {provider} n’est pas autorisé à se connecter ici. Contactez l’opérateur de ce serveur si vous pensez qu’il devrait l’être.",

    name_saved: "Votre nom est enregistré.",
    confirm_with_email: "Saisissez exactement votre adresse e-mail pour confirmer.",
    account_deleted: "Votre compte et tout ce qu’il a envoyé sont supprimés.",
    token_revoked: "Le jeton est révoqué.",
    cli_code_invalid: "Ce code n’attend pas d’approbation, ou il a expiré. Relancez zs login.",
    share_deleted: "Le partage est supprimé.",
    dropbox_deleted: "La boîte de dépôt et tout son contenu sont supprimés.",

    sign_in_subject: "Connexion à {site}",
    sign_in_intro: "Ouvrez ce lien pour vous connecter. Il ne fonctionne qu’une fois, pendant {minutes} minutes.",
    sign_in_button: "Se connecter à {site}",
    sign_in_code: "Ou saisissez ce code sur la page où vous l’avez demandé :",
    sign_in_ignore: "Si vous n’avez pas demandé à vous connecter, ignorez cet e-mail. Personne ne peut se connecter sans lui.",

    files_subject: "Nouveaux fichiers dans votre boîte de dépôt {site}",
    files_heading: "Quelqu’un vous a envoyé des fichiers",
    files_intro: "De nouveaux fichiers sont arrivés dans l’une de vos boîtes de dépôt {site}. Ils sont chiffrés : ouvrez-les avec le lien de la boîte de dépôt que vous avez conservé en la créant.",
    files_expiry: "La boîte de dépôt et tout son contenu seront supprimés le {date}.",
    files_frequency: "Vous recevez au plus un e-mail par heure et par boîte de dépôt. Si vous n’avez pas créé de boîte de dépôt, ignorez cet e-mail.",

    months: [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ],
    date_time: "{day} {month} {year} à {time} UTC",
};
