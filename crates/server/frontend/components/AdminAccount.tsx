import { Badge } from '@fluxui-dev/react';
import type { TFunction } from 'i18next';
import { useTranslation } from 'react-i18next';

/** An account as the admin pages see it, from `admin_accounts::summary`. */
export interface AdminAccount {
    id: number;
    name: string | null;
    email: string;
    avatar: string;
    provider: string | null;
    verified: boolean;
    isAdmin: boolean;
    suspendedAt: string | null;
    createdAt: string;
}

const PROVIDERS: Record<string, string> = {
    github: 'GitHub',
    gitlab: 'GitLab',
    google: 'Google',
    microsoft: 'Microsoft',
    infomaniak: 'Infomaniak',
};

/** The provider the account last signed in with, or email for accounts that only sign in by email. */
export function signInMethod(account: AdminAccount, t: TFunction): string {
    if (!account.provider) {
        return t('admin.emailSignIn');
    }

    return PROVIDERS[account.provider] ?? account.provider;
}

export function AccountBadges({ account }: { account: AdminAccount }) {
    const { t } = useTranslation();

    return (
        <>
            {account.isAdmin && (
                <Badge size="sm" color="blue">
                    {t('admin.badges.admin')}
                </Badge>
            )}
            {account.suspendedAt && (
                <Badge size="sm" color="red">
                    {t('admin.badges.suspended')}
                </Badge>
            )}
            {!account.verified && <Badge size="sm">{t('admin.badges.unverified')}</Badge>}
        </>
    );
}
