import '../css/app.css';
import { FluxProvider } from '@fluxui-dev/react/inertia';
import { createInertiaApp, router } from '@inertiajs/react';
import { cleanUp } from './transfer/sink';

void createInertiaApp({
    title: (title) => (title ? `${title} · zeroshare` : 'zeroshare'),
    // Its styles are injected inline, which the content security policy blocks.
    progress: false,
    withApp: (app) => <FluxProvider toast={false}>{app}</FluxProvider>,
});

// There's nothing to clean up in browsers without private storage.
cleanUp().catch(() => undefined);

if (import.meta.env.DEV) {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
