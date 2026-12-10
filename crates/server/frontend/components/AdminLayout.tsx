import {
    Avatar,
    Brand,
    Dropdown,
    Header,
    Heading,
    Main,
    Navbar,
    Profile,
    Sidebar,
    Spacer,
    Text,
} from '@fluxui-dev/react';
import {
    ArrowRightStartOnRectangleIcon,
    ArrowUturnLeftIcon,
    Bars2Icon,
    ChartBarIcon,
    FlagIcon,
    FolderIcon,
    LockClosedIcon,
    UserCircleIcon,
    UsersIcon,
} from '@fluxui-dev/react/icons';
import { router } from '@inertiajs/react';
import { type ComponentType, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { localize } from '../i18n';
import { useShared } from '../lib/shared';
import { ConfirmModal } from './ConfirmModal';

interface Section {
    href: string;
    icon: ComponentType;
    label: string;
    current: boolean;
    /** What waits there, which a badge shows when there is any. */
    waiting?: number;
}

/**
 * The admin pages' frame: a header with the sections, which a sidebar replaces on small screens, and the
 * page in an inset panel below. It covers the public pages' background, which would only distract here.
 */
export function AdminLayout({ title, children }: { title?: string; children?: ReactNode }) {
    const { t } = useTranslation();
    const { attention, brand, user, localizedPath } = useShared();
    const path = localizedPath ?? '';

    const sections: Section[] = [
        { href: '/admin', icon: ChartBarIcon, label: t('admin.overview'), current: path === '/admin' },
        {
            href: '/admin/accounts',
            icon: UsersIcon,
            label: t('admin.accounts'),
            current: path.startsWith('/admin/accounts'),
        },
        {
            href: '/admin/shares',
            icon: FolderIcon,
            label: t('admin.shares.title'),
            current: path.startsWith('/admin/shares'),
            waiting: attention?.heldShares,
        },
        {
            href: '/admin/reports',
            icon: FlagIcon,
            label: t('admin.reports.title'),
            current: path.startsWith('/admin/reports'),
            waiting: attention?.openReports,
        },
    ];

    const brandProps = brand?.logo
        ? { logo: brand.logo, logoDark: brand.logoDark ?? brand.logo, alt: brand.name }
        : {
              name: brand?.name ?? 'zeroshare',
              logo: brand ? undefined : <LockClosedIcon variant="mini" className="size-4 text-accent" />,
          };

    return (
        <div className="min-h-dvh bg-zinc-50 dark:bg-zinc-900">
            <Header className="bg-zinc-50 dark:bg-zinc-900">
                <Sidebar.Toggle className="lg:hidden" icon={Bars2Icon} inset="left" aria-label={t('layout.menu')} />
                <Brand href={localize('/admin')} {...brandProps} className="max-lg:hidden" />
                <Navbar aria-label={t('admin.sections')} className="-mb-px max-lg:hidden">
                    {sections.map(({ href, icon, label, current, waiting }) => (
                        <Navbar.Item
                            key={href}
                            href={localize(href)}
                            icon={icon}
                            current={current}
                            badge={waiting || null}
                        >
                            {label}
                        </Navbar.Item>
                    ))}
                </Navbar>
                <Spacer />
                <Navbar className="me-4 max-lg:hidden">
                    <Navbar.Item href={localize('/')} icon={ArrowUturnLeftIcon} current={false}>
                        {t('admin.backToSite')}
                    </Navbar.Item>
                </Navbar>
                {user && (
                    <Dropdown align="end">
                        <Dropdown.Trigger>
                            <Profile
                                aria-label={t('layout.yourAccount')}
                                avatar={
                                    <Avatar
                                        src={user.avatar}
                                        name={user.name ?? undefined}
                                        alt=""
                                        size="sm"
                                        className="squircle"
                                    />
                                }
                            />
                        </Dropdown.Trigger>
                        <Dropdown.Menu>
                            <div className="min-w-0 px-2 py-1.5">
                                {user.name && (
                                    <Text variant="strong" className="truncate">
                                        {user.name}
                                    </Text>
                                )}
                                <Text size="sm" className="truncate">
                                    {user.email}
                                </Text>
                            </div>
                            <Dropdown.Separator />
                            <Dropdown.Item href={localize('/account')} icon={UserCircleIcon}>
                                {t('layout.account')}
                            </Dropdown.Item>
                            <Dropdown.Item href={localize('/')} icon={ArrowUturnLeftIcon}>
                                {t('admin.backToSite')}
                            </Dropdown.Item>
                            <Dropdown.Separator />
                            <Dropdown.Item icon={ArrowRightStartOnRectangleIcon} onClick={() => router.post('/logout')}>
                                {t('common.signOut')}
                            </Dropdown.Item>
                        </Dropdown.Menu>
                    </Dropdown>
                )}
            </Header>

            <Sidebar sticky collapsible="mobile" className="bg-zinc-50 lg:hidden dark:bg-zinc-900">
                <Sidebar.Header>
                    <Sidebar.Brand href={localize('/admin')} {...brandProps} />
                    <Sidebar.Collapse />
                </Sidebar.Header>
                <Sidebar.Nav aria-label={t('admin.sections')}>
                    {sections.map(({ href, icon, label, current, waiting }) => (
                        <Sidebar.Item
                            key={href}
                            href={localize(href)}
                            icon={icon}
                            current={current}
                            badge={waiting || null}
                        >
                            {label}
                        </Sidebar.Item>
                    ))}
                </Sidebar.Nav>
                <Sidebar.Spacer />
                <Sidebar.Nav>
                    <Sidebar.Item href={localize('/')} icon={ArrowUturnLeftIcon} current={false}>
                        {t('admin.backToSite')}
                    </Sidebar.Item>
                </Sidebar.Nav>
            </Sidebar>

            <Main inset container className="lg:mt-0">
                {title && (
                    <Heading level={1} size="xl" className="mb-8 text-balance">
                        {title}
                    </Heading>
                )}
                <div className="space-y-6">{children}</div>
            </Main>
            <ConfirmModal />
        </div>
    );
}
