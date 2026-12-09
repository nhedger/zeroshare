import { Navbar } from '@fluxui-dev/react';
import { ChartBarIcon, UsersIcon } from '@fluxui-dev/react/icons';
import { usePage } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';

/** Switches between the admin pages. */
export function AdminNav() {
    const { t } = useTranslation();
    const path = new URL(usePage().url, location.origin).pathname;

    return (
        <Navbar aria-label={t('admin.sections')} className="-ml-3">
            <Navbar.Item href="/admin" icon={ChartBarIcon} current={path === '/admin'} className="after:hidden">
                {t('admin.overview')}
            </Navbar.Item>
            <Navbar.Item
                href="/admin/accounts"
                icon={UsersIcon}
                current={path.startsWith('/admin/accounts')}
                className="after:hidden"
            >
                {t('admin.accounts')}
            </Navbar.Item>
        </Navbar>
    );
}
