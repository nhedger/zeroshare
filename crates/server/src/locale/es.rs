use super::Text;

pub const TEXT: Text = Text {
    page_expired: "La página ha caducado. Inténtalo de nuevo.",

    address_not_allowed: "Este servidor no acepta cuentas para esa dirección.",
    too_many_links: "Ya hemos enviado varios enlaces a esta dirección. Usa uno de ellos o inténtalo más tarde.",
    address_no_longer_allowed: "Este servidor ya no acepta cuentas para esa dirección.",
    wrong_code: "Ese código no es correcto o ha caducado. Revisa el correo o pide uno nuevo.",
    link_expired: "Ese enlace de inicio de sesión ha caducado o ya se ha usado. Pide uno nuevo.",
    account_no_longer_allowed: "Este servidor ya no acepta cuentas para {email}.",
    account_not_allowed: "Este servidor no acepta cuentas para {email}.",
    email_unconfirmed: "{provider} no ha confirmado tu dirección de correo, así que no puedes iniciar sesión aquí con esa cuenta.",
    claim_missing: "Tu cuenta de {provider} no tiene permiso para iniciar sesión aquí. Consulta al operador de este servidor si crees que debería tenerlo.",

    name_saved: "Tu nombre se ha guardado.",
    confirm_with_email: "Escribe exactamente tu dirección de correo para confirmar.",
    account_deleted: "Tu cuenta y todo lo que envió se han eliminado.",
    token_revoked: "El token se ha revocado.",
    cli_code_invalid: "Ese código no está esperando aprobación o ha caducado. Vuelve a ejecutar zs login.",
    share_deleted: "El envío se ha eliminado.",
    dropbox_deleted: "El buzón y todo su contenido se han eliminado.",

    sign_in_subject: "Inicia sesión en {site}",
    sign_in_intro: "Abre este enlace para iniciar sesión. Funciona una sola vez, durante {minutes} minutos.",
    sign_in_button: "Iniciar sesión en {site}",
    sign_in_code: "O introduce este código en la página donde lo pediste:",
    sign_in_ignore: "Si no has pedido iniciar sesión, puedes ignorar este correo. Nadie puede iniciar sesión sin él.",

    files_subject: "Archivos nuevos en tu buzón de {site}",
    files_heading: "Alguien te ha enviado archivos",
    files_intro: "Han llegado archivos nuevos a uno de tus buzones de {site}. Están cifrados, así que ábrelos con el enlace del buzón que guardaste al crearlo.",
    files_expiry: "El buzón y todo su contenido se eliminarán el {date}.",
    files_frequency: "Recibes como máximo un correo por hora y buzón. Si no has creado ningún buzón, puedes ignorar este correo.",

    months: [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],
    date_time: "{day} de {month} de {year} a las {time} UTC",
};
