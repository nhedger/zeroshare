import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: ['public/**', 'storage/**', 'frontend/wasm/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'public/**', 'resources/views/**', 'frontend/wasm/**'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'frontend/app.tsx',
            refresh: ['resources/views/**'],
            // The Rust server uses HTTP by default.
            detectTls: false,
        }),
        inertia(),
        react(),
        tailwindcss(),
    ]),
    // The Laravel plugin points @ at resources/js.
    resolve: { alias: { '@': '/frontend' } },
    // Pages import these lazily, so Vite would otherwise find them mid-session and reload.
    optimizeDeps: {
        include: ['@base-ui/react/collapsible', '@fluxui-dev/react', '@fluxui-dev/react/icons', 'client-zip'],
    },
    worker: { format: 'es' },
    test: { setupFiles: ['frontend/test-setup.ts'] },
    server: {
        host: 'localhost',
        // The app writes to storage/, which isn't a change to the frontend.
        watch: { ignored: ['**/storage/**'] },
    },
});
