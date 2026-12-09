import { Avatar, Button, Dropdown, Heading, Link, Navbar, Text } from '@fluxui-dev/react';
import {
    ArrowRightStartOnRectangleIcon,
    Bars3Icon,
    ChevronUpDownIcon,
    LanguageIcon,
    LockClosedIcon,
    ShieldCheckIcon,
    UserCircleIcon,
} from '@fluxui-dev/react/icons';
import { router, usePage } from '@inertiajs/react';
import type { MouseEvent, ReactNode } from 'react';
import { Trans, useTranslation } from 'react-i18next';
import { currentLocale, i18next, LOCALES } from '../i18n';
import { useShared } from '../shared';
import { InstallCli } from './InstallCli';

export function Layout({
    title,
    intro,
    narrow = false,
    bare = false,
    children,
}: {
    title: string;
    intro?: ReactNode;
    /** Keeps a short form, such as signing in, to a comfortable width. */
    narrow?: boolean;
    /** Shows only the logo in the header, for signing in, where the rest would lead away. */
    bare?: boolean;
    children?: ReactNode;
}) {
    const { t } = useTranslation();
    const { accounts, brand, history, user } = useShared();
    const path = usePage().url.split(/[?#]/)[0];

    return (
        <div className="mx-auto flex min-h-dvh max-w-2xl flex-col px-5 py-6 sm:py-10">
            <header
                className={`flex flex-wrap items-center gap-x-4 gap-y-1 ${bare ? 'justify-center' : 'justify-between'}`}
            >
                <Link
                    href="/"
                    variant="ghost"
                    className="flex items-center gap-1.5 text-base font-semibold tracking-tight text-zinc-900 dark:text-white"
                >
                    {brand?.logo ? (
                        <>
                            <img src={brand.logo} alt={brand.name} className="h-7 w-auto max-w-48 dark:hidden" />
                            <img
                                src={brand.logoDark ?? brand.logo}
                                alt={brand.name}
                                className="hidden h-7 w-auto max-w-48 dark:block"
                            />
                        </>
                    ) : brand ? (
                        brand.name
                    ) : (
                        <>
                            <LockClosedIcon variant="mini" className="size-4 text-accent" />
                            zeroshare
                        </>
                    )}
                </Link>
                {!bare && (
                    <>
                        <Navbar className="ml-auto max-sm:hidden">
                            <Navbar.Item
                                href="/"
                                current={path === '/'}
                                className="after:hidden"
                                {...visitOnPress('/')}
                            >
                                {t('layout.send')}
                            </Navbar.Item>
                            <Navbar.Item
                                href="/dropbox"
                                current={path === '/dropbox'}
                                className="after:hidden"
                                {...visitOnPress('/dropbox')}
                            >
                                {t('layout.receive')}
                            </Navbar.Item>
                            {history && (
                                <Navbar.Item
                                    href="/history"
                                    current={path === '/history'}
                                    className="after:hidden"
                                    {...visitOnPress('/history')}
                                >
                                    {t('history.title')}
                                </Navbar.Item>
                            )}
                        </Navbar>
                        <InstallCli />
                        <div className="flex items-center gap-2 max-sm:ml-auto">
                            {accounts &&
                                (user ? (
                                    <Dropdown align="end">
                                        <Dropdown.Trigger>
                                            <button
                                                type="button"
                                                aria-label={t('layout.yourAccount')}
                                                className="squircle flex cursor-pointer transition hover:opacity-80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                                            >
                                                <Avatar
                                                    src={user.avatar}
                                                    name={user.name ?? undefined}
                                                    alt=""
                                                    size="sm"
                                                    className="squircle"
                                                />
                                            </button>
                                        </Dropdown.Trigger>
                                        <Dropdown.Menu>
                                            <div className="flex items-center gap-3 px-2 py-1.5">
                                                <Avatar
                                                    src={user.avatar}
                                                    name={user.name ?? undefined}
                                                    alt=""
                                                    size="sm"
                                                    className="squircle"
                                                />
                                                <div className="min-w-0">
                                                    {user.name && (
                                                        <Text variant="strong" className="truncate">
                                                            {user.name}
                                                        </Text>
                                                    )}
                                                    <Text size="sm" className="truncate">
                                                        {user.email}
                                                    </Text>
                                                </div>
                                            </div>
                                            <Dropdown.Separator />
                                            <Dropdown.Item href="/account" icon={UserCircleIcon}>
                                                {t('layout.account')}
                                            </Dropdown.Item>
                                            {user.isAdmin && (
                                                <Dropdown.Item href="/admin" icon={ShieldCheckIcon}>
                                                    {t('layout.admin')}
                                                </Dropdown.Item>
                                            )}
                                            <Dropdown.Separator />
                                            <Dropdown.Item
                                                icon={ArrowRightStartOnRectangleIcon}
                                                onClick={() => router.post('/logout')}
                                            >
                                                {t('common.signOut')}
                                            </Dropdown.Item>
                                        </Dropdown.Menu>
                                    </Dropdown>
                                ) : (
                                    <Button href="/login" variant="ghost" size="sm">
                                        {t('common.signIn')}
                                    </Button>
                                ))}
                            <Dropdown align="end" className="sm:hidden">
                                <Dropdown.Trigger>
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        square
                                        icon={Bars3Icon}
                                        aria-label={t('layout.menu')}
                                    />
                                </Dropdown.Trigger>
                                <Dropdown.Menu>
                                    <Dropdown.Item href="/">{t('layout.send')}</Dropdown.Item>
                                    <Dropdown.Item href="/dropbox">{t('layout.receive')}</Dropdown.Item>
                                    {history && <Dropdown.Item href="/history">{t('history.title')}</Dropdown.Item>}
                                </Dropdown.Menu>
                            </Dropdown>
                        </div>
                    </>
                )}
            </header>
            <main
                className={
                    narrow
                        ? 'mx-auto flex w-full max-w-sm flex-1 flex-col justify-center py-10 sm:pb-24'
                        : 'flex-1 py-10 sm:py-16'
                }
            >
                <Heading level={1} size="2xl" className={narrow ? 'text-center text-balance' : 'text-balance'}>
                    {title}
                </Heading>
                {intro && (
                    <Text size="lg" className={`mt-2 max-w-prose wrap-anywhere ${narrow ? 'text-center' : ''}`}>
                        {intro}
                    </Text>
                )}
                <div className="mt-8 space-y-6">{children}</div>
            </main>
            <footer className="flex flex-col items-center gap-3 pt-6 text-xs text-zinc-500 sm:flex-row sm:justify-between dark:text-zinc-400">
                <div className="flex items-center gap-3">
                    <p className="inline-flex items-center gap-1">
                        <Trans i18nKey="layout.poweredBy" components={{ brand: <PoweredBy /> }} />
                    </p>
                    <span aria-hidden="true">·</span>
                    <p className="inline-flex items-center gap-1.5">
                        <Trans i18nKey="layout.madeIn" components={{ flag: <SwissFlag /> }} />
                    </p>
                </div>
                <div className="flex items-center gap-4">
                    <nav aria-label={t('layout.legal')} className="flex items-center gap-4">
                        <a href="/privacy" className={FOOTER_LINK} {...visitOnPress('/privacy')}>
                            {t('layout.privacy')}
                        </a>
                        <a href="/terms" className={FOOTER_LINK} {...visitOnPress('/terms')}>
                            {t('layout.terms')}
                        </a>
                    </nav>
                    <Languages />
                </div>
            </footer>
        </div>
    );
}

function PoweredBy({ children }: { children?: ReactNode }) {
    return (
        <>
            <LockClosedIcon variant="micro" className="size-3 text-accent" />
            <span className="font-semibold text-zinc-700 dark:text-zinc-300">{children}</span>
        </>
    );
}

/** The Swiss flag, with the country's name for screen readers. */
function SwissFlag({ children }: { children?: ReactNode }) {
    return (
        <>
            <svg viewBox="0 0 32 32" aria-hidden="true" className="size-3.5 rounded-[2px]">
                <rect width="32" height="32" fill="#DA291C" />
                <path d="M13 6h6v7h7v6h-7v7h-6v-7H6v-6h7z" fill="#fff" />
            </svg>
            <span className="sr-only">{children}</span>
        </>
    );
}

const FOOTER_LINK = 'underline-offset-4 hover:text-zinc-800 hover:underline dark:hover:text-white';

/** Switches the page's language, and has the server remember it for its own messages. */
function Languages() {
    const { t } = useTranslation();
    const current = currentLocale();
    const choose = (code: string) =>
        void i18next
            .changeLanguage(code)
            .then(() => router.put('/locale', { locale: code }, { preserveScroll: true, preserveState: true }));

    return (
        <Dropdown align="end">
            <Dropdown.Trigger>
                <Button
                    variant="ghost"
                    size="xs"
                    icon={LanguageIcon}
                    iconTrailing={ChevronUpDownIcon}
                    aria-label={t('layout.language')}
                    className="-mr-2 text-zinc-500 dark:text-zinc-400"
                >
                    {LOCALES.find(({ code }) => code === current)?.name}
                </Button>
            </Dropdown.Trigger>
            <Dropdown.Menu>
                <Dropdown.RadioGroup value={current} onValueChange={(code: string) => choose(code)}>
                    {LOCALES.map(({ code, name }) => (
                        <Dropdown.Radio key={code} value={code} lang={code}>
                            {name}
                        </Dropdown.Radio>
                    ))}
                </Dropdown.RadioGroup>
            </Dropdown.Menu>
        </Dropdown>
    );
}

/** The link a mouse press started a visit to, so that its click doesn't start another. */
let pressed: string | null = null;

/** Starts the visit as the mouse goes down rather than when it comes up, which feels quicker. */
function visitOnPress(href: string) {
    return {
        onMouseDown: (event: MouseEvent<HTMLElement>) => {
            if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) {
                return;
            }
            pressed = href;
            router.visit(href);
        },
        onClick: (event: MouseEvent<HTMLElement>) => {
            if (pressed === href) {
                pressed = null;
                event.preventDefault();
            }
        },
    };
}
