import { Button, Separator } from '@fluxui-dev/react';
import { KeyIcon } from '@fluxui-dev/react/icons';
import type { ReactElement } from 'react';
import { useTranslation } from 'react-i18next';
import type { SignInProvider } from '../lib/shared';
import { LastUsed } from './LastUsed';

/** Links to sign in with each provider. They leave the app, so they're plain links rather than Inertia visits. */
export function SignInProviders({
    providers,
    separated,
    lastUsed,
}: {
    providers: SignInProvider[];
    separated: boolean;
    lastUsed: string | null;
}) {
    const { t } = useTranslation();
    if (providers.length === 0) {
        return null;
    }
    // Without the email form, the providers are the page's main actions: stacked, and saying what they do.
    // The only one is the main button.
    const stacked = !separated;
    const only = stacked && providers.length === 1;

    return (
        <>
            {separated && <Separator text={t('signInProviders.or')} />}
            <div
                className="grid gap-3"
                style={{ gridTemplateColumns: `repeat(${stacked ? 1 : columns(providers.length)}, minmax(0, 1fr))` }}
            >
                {providers.map((provider) => (
                    <LastUsed key={provider.id} shown={lastUsed === provider.id}>
                        <Button
                            variant={only ? 'primary' : undefined}
                            icon={
                                only ? (
                                    <span className="flex size-5 items-center justify-center rounded bg-white">
                                        {logo(provider)}
                                    </span>
                                ) : (
                                    logo(provider)
                                )
                            }
                            aria-label={
                                stacked ? undefined : t('signInProviders.continueWith', { name: provider.name })
                            }
                            render={<a href={`/auth/${provider.id}/redirect`} />}
                        >
                            {stacked ? t('signInProviders.continueWith', { name: provider.name }) : provider.name}
                        </Button>
                    </LastUsed>
                ))}
            </div>
        </>
    );
}

/** Fills rows evenly: up to three side by side, and four as two rows of two. */
function columns(count: number): number {
    return count === 4 ? 2 : Math.min(count, 3);
}

function logo(provider: SignInProvider) {
    return provider.icon ? (
        <img src={provider.icon} alt="" className="size-4 object-contain" />
    ) : (
        providerIcon(provider.id)
    );
}

/** Each provider's own mark, which people look for on a sign-in button. Infomaniak's is from Simple Icons. */
const MARKS: Record<string, ReactElement> = {
    github: (
        <svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true" className="size-4">
            <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z" />
        </svg>
    ),
    google: (
        <svg viewBox="0 0 48 48" aria-hidden="true" className="size-4">
            <path
                fill="#FFC107"
                d="M43.6 20.5H42V20H24v8h11.3C33.7 32.7 29.2 36 24 36c-6.6 0-12-5.4-12-12s5.4-12 12-12c3.1 0 5.8 1.2 7.9 3.1l5.7-5.7C34 6.1 29.3 4 24 4 12.9 4 4 12.9 4 24s8.9 20 20 20 20-8.9 20-20c0-1.3-.1-2.4-.4-3.5z"
            />
            <path
                fill="#FF3D00"
                d="m6.3 14.7 6.6 4.8C14.7 15.1 19 12 24 12c3.1 0 5.8 1.2 7.9 3.1l5.7-5.7C34 6.1 29.3 4 24 4 16.3 4 9.7 8.3 6.3 14.7z"
            />
            <path
                fill="#4CAF50"
                d="M24 44c5.2 0 9.9-2 13.4-5.2l-6.2-5.2C29.2 35.1 26.7 36 24 36c-5.2 0-9.6-3.3-11.3-8l-6.5 5C9.5 39.6 16.2 44 24 44z"
            />
            <path
                fill="#1976D2"
                d="M43.6 20.5H42V20H24v8h11.3c-.8 2.2-2.2 4.2-4.1 5.6l6.2 5.2C37 39.2 44 34 44 24c0-1.3-.1-2.4-.4-3.5z"
            />
        </svg>
    ),
    gitlab: (
        <svg viewBox="0 0 24 24" fill="#FC6D26" aria-hidden="true" className="size-4">
            <path d="m23.6004 9.5927-.0337-.0862L20.3.9814a.851.851 0 0 0-.3362-.405.8748.8748 0 0 0-.9997.0539.8748.8748 0 0 0-.29.4399l-2.2055 6.748H7.5375l-2.2057-6.748a.8573.8573 0 0 0-.29-.4412.8748.8748 0 0 0-.9997-.0537.8585.8585 0 0 0-.3362.4049L.4332 9.5015l-.0325.0862a6.0657 6.0657 0 0 0 2.0119 7.0105l.0113.0087.03.0213 4.976 3.7264 2.462 1.8633 1.4995 1.1321a1.0085 1.0085 0 0 0 1.2197 0l1.4995-1.1321 2.4619-1.8633 5.006-3.7489.0125-.01a6.0682 6.0682 0 0 0 2.0094-7.003z" />
        </svg>
    ),
    infomaniak: (
        <svg viewBox="0 0 24 24" fill="#0098FF" aria-hidden="true" className="size-4">
            <path d="M2.4 0A2.395 2.395 0 0 0 0 2.4v19.2C0 22.9296 1.0704 24 2.4 24h19.2c1.3296 0 2.4-1.0704 2.4-2.4V2.4C24 1.0704 22.9296 0 21.6 0H10.112v11.7119l3.648-4.128h6l-4.58 4.3506 4.868 8.1296h-5.52l-2.5938-5.0211L10.112 16.8v3.264H5.12V0Z" />
        </svg>
    ),
    microsoft: (
        <svg viewBox="0 0 21 21" aria-hidden="true" className="size-4">
            <path fill="#F25022" d="M0 0h10v10H0z" />
            <path fill="#7FBA00" d="M11 0h10v10H11z" />
            <path fill="#00A4EF" d="M0 11h10v10H0z" />
            <path fill="#FFB900" d="M11 11h10v10H11z" />
        </svg>
    ),
};

function providerIcon(provider: string): ReactElement {
    return MARKS[provider] ?? <KeyIcon variant="micro" />;
}
