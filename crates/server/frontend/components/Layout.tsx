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
import { router } from '@inertiajs/react';
import { useEffect, type MouseEvent, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { currentLocale, i18next, isLocale, type Locale, LOCALES, localize } from '../i18n';
import { useShared } from '../lib/shared';
import { InstallCli } from './InstallCli';
import { ConfirmModal } from './ConfirmModal';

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
    const { accounts, brand, history, user, localizedPath } = useShared();
    const path = localizedPath ?? '';

    return (
        <div className="mx-auto flex min-h-dvh max-w-2xl flex-col px-5 py-6 sm:py-10">
            <header
                className={`flex flex-wrap items-center gap-x-4 gap-y-1 ${bare ? 'justify-center' : 'justify-between'}`}
            >
                <Link
                    href={localize('/')}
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
                                href={localize('/')}
                                current={path === '/'}
                                className="after:hidden"
                                {...visitOnPress(localize('/'))}
                            >
                                {t('layout.send')}
                            </Navbar.Item>
                            <Navbar.Item
                                href={localize('/dropbox')}
                                current={path === '/dropbox'}
                                className="after:hidden"
                                {...visitOnPress(localize('/dropbox'))}
                            >
                                {t('layout.receive')}
                            </Navbar.Item>
                            {history && (
                                <Navbar.Item
                                    href={localize('/history')}
                                    current={path === '/history'}
                                    className="after:hidden"
                                    {...visitOnPress(localize('/history'))}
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
                                            <Dropdown.Item href={localize('/account')} icon={UserCircleIcon}>
                                                {t('layout.account')}
                                            </Dropdown.Item>
                                            {user.isAdmin && (
                                                <Dropdown.Item href={localize('/admin')} icon={ShieldCheckIcon}>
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
                                    <Button href={localize('/login')} variant="ghost" size="sm">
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
                                    <Dropdown.Item href={localize('/')}>{t('layout.send')}</Dropdown.Item>
                                    <Dropdown.Item href={localize('/dropbox')}>{t('layout.receive')}</Dropdown.Item>
                                    {history && (
                                        <Dropdown.Item href={localize('/history')}>{t('history.title')}</Dropdown.Item>
                                    )}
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
            {/* Three columns on wider screens, so the legal links sit in the middle whatever the sides' widths. */}
            <footer className="flex flex-col items-center gap-3 pt-6 text-xs text-zinc-500 sm:grid sm:grid-cols-[1fr_auto_1fr] sm:gap-4 dark:text-zinc-400">
                <p className="inline-flex items-center gap-1 sm:justify-self-start">
                    <Wordmark />
                </p>
                <nav aria-label={t('layout.legal')} className="flex items-center gap-4">
                    <a href={localize('/privacy')} className={FOOTER_LINK} {...visitOnPress(localize('/privacy'))}>
                        {t('layout.privacy')}
                    </a>
                    <a href={localize('/abuse')} className={FOOTER_LINK} {...visitOnPress(localize('/abuse'))}>
                        {t('layout.report')}
                    </a>
                    <a href={localize('/terms')} className={FOOTER_LINK} {...visitOnPress(localize('/terms'))}>
                        {t('layout.terms')}
                    </a>
                </nav>
                <div className="sm:justify-self-end">
                    <Languages />
                </div>
            </footer>
            <ConfirmModal />
        </div>
    );
}

/** The product's name, which the footer shows as it is. */
function Wordmark() {
    return (
        <span className="inline-flex items-center gap-1 font-semibold text-zinc-700 dark:text-zinc-300">
            <LockClosedIcon variant="micro" className="size-3 text-accent" />
            zeroshare
        </span>
    );
}

const FOOTER_LINK = 'underline-offset-4 hover:text-zinc-800 hover:underline dark:hover:text-white';

/**
 * Switches to the same page in another language, at its address in that language, and has the server
 * remember it for its own messages. Pages people share keep their address, and their fragment, which
 * may hold a key.
 */
function Languages() {
    const { t } = useTranslation();
    const { locale, localizedPath } = useShared();
    const current = currentLocale();
    const currentName = LOCALES.find(({ code }) => code === current)?.name;
    // Going back to a page in another language shows it in that one.
    useEffect(() => {
        if (isLocale(locale) && locale !== currentLocale()) {
            void i18next.changeLanguage(locale);
        }
    }, [locale]);
    const choose = (code: Locale) => {
        const page = localizedPath === null ? location.pathname : localize(localizedPath, code);
        const { hash } = location;
        void i18next.changeLanguage(code).then(() =>
            router.put(
                '/locale',
                { locale: code, to: page + location.search },
                {
                    preserveScroll: true,
                    preserveState: true,
                    onSuccess: () => {
                        if (hash && !location.hash) {
                            window.history.replaceState(window.history.state, '', location.href + hash);
                        }
                    },
                },
            ),
        );
    };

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
                    {currentName}
                </Button>
            </Dropdown.Trigger>
            <Dropdown.Menu>
                <Dropdown.RadioGroup value={current} onValueChange={(code: string) => isLocale(code) && choose(code)}>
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
