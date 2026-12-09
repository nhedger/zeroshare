import { Button, Separator } from '@fluxui-dev/react';
import { useTranslation } from 'react-i18next';
import type { SignInProvider } from '../shared';
import { LastUsed } from './LastUsed';
import { providerIcon } from './ProviderIcon';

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
