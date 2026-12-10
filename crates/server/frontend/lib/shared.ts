import { usePage } from '@inertiajs/react';

/** The props that every page gets, from `HandleInertiaRequests::share`. */
export interface Shared {
    /** Whether this server offers accounts at all. */
    accounts: boolean;
    /** Whether the header links to the history page, which is closed to guests where only accounts can send. */
    history: boolean;
    /** The page's language, which `i18n` has loaded. */
    locale: string;
    /** The page without its language, to show it in another, or null where the address is the same in each. */
    localizedPath: string | null;
    /** The operator's own name and logo, in place of zeroshare's. */
    brand: { name: string; logo: string | null; logoDark: string | null } | null;
    user: { name: string | null; email: string; avatar: string; isAdmin: boolean } | null;
    /** What waits for an admin, on the admin pages only. */
    attention: { openReports: number; heldShares: number } | null;
    [key: string]: unknown;
}

export function useShared(): Shared {
    return usePage<Shared>().props;
}

export interface SignInProvider {
    id: string;
    name: string;
    /** A `data:image/` URL for providers without a built-in icon. */
    icon: string | null;
}

/** What a page needs to know before it sends, from `share_pages::sending`. */
/** How large a share may be, in bytes, and how long it may live, in seconds. */
export interface Limits {
    maxSize: number;
    maxExpiry: number;
}

export interface Sending {
    /** A pass to send as the signed-in account. */
    pass: string | null;
    needsUploadToken: boolean;
    needsAccount: boolean;
    /** Whether this visitor may ask for emails, which the operator may keep to accounts. */
    mayNotify: boolean;
}
