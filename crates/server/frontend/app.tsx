import './app.css';
import { FluxProvider } from '@fluxui-dev/react/inertia';
import { createInertiaApp, router } from '@inertiajs/react';
import { initReactI18next } from 'react-i18next';
import { Background } from './components/Background';
import { startI18n } from './i18n';
import { cleanUp } from './transfer/receive/sink';

/** The first page's props, for what the app needs before it renders. */
const firstProps: { brand?: { name?: string }; locale?: string } = (() => {
    try {
        return JSON.parse(document.querySelector('script[data-page="app"]')?.textContent ?? '{}').props ?? {};
    } catch {
        return {};
    }
})();

/** The operator's brand name, which doesn't change between pages. */
const siteName = firstProps.brand?.name ?? 'zeroshare';

// Pages render in their language from the start, so it loads first.
void startI18n(firstProps.locale, [initReactI18next]).then(() =>
    createInertiaApp({
        title: (title) => (title ? `${title} · ${siteName}` : siteName),
        // Its styles are injected inline, which the content security policy blocks.
        progress: false,
        withApp: (app) => (
            <FluxProvider>
                <Background />
                {app}
            </FluxProvider>
        ),
    }),
);

// There's nothing to clean up in browsers without private storage.
cleanUp().catch(() => undefined);

if (import.meta.env.DEV) {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
