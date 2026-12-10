import { Navbar } from '@fluxui-dev/react';
import { ChartBarIcon, FlagIcon, FolderIcon, UsersIcon } from '@fluxui-dev/react/icons';
import { useTranslation } from 'react-i18next';
import { localize } from '../i18n';
import { useShared } from '../shared';

/** Switches between the admin pages. */
export function AdminNav() {
    const { t } = useTranslation();
    const path = useShared().localizedPath ?? '';

    return (
        <Navbar
            aria-label={t('admin.sections')}
            className="-ml-3 max-w-[calc(100%+0.75rem)] overflow-x-auto [scrollbar-width:none]"
        >
            <Navbar.Item
                href={localize('/admin')}
                icon={ChartBarIcon}
                current={path === '/admin'}
                className="after:hidden"
            >
                {t('admin.overview')}
            </Navbar.Item>
            <Navbar.Item
                href={localize('/admin/accounts')}
                icon={UsersIcon}
                current={path.startsWith('/admin/accounts')}
                className="after:hidden"
            >
                {t('admin.accounts')}
            </Navbar.Item>
            <Navbar.Item
                href={localize('/admin/shares')}
                icon={FolderIcon}
                current={path.startsWith('/admin/shares')}
                className="after:hidden"
            >
                {t('admin.shares.title')}
            </Navbar.Item>
            <Navbar.Item
                href={localize('/admin/reports')}
                icon={FlagIcon}
                current={path.startsWith('/admin/reports')}
                className="after:hidden"
            >
                {t('admin.reports.title')}
            </Navbar.Item>
        </Navbar>
    );
}
