/** Starts a module worker from a `?worker&url` import, from the page or from another worker. */
export function spawnWorker(scriptUrl: string): Worker {
    if (!import.meta.env.DEV) {
        return new Worker(scriptUrl, { type: 'module' });
    }
    // Vite's development server is on another origin, which workers can only import from.
    const url = new URL(scriptUrl, import.meta.url).href;
    const script = new Blob([`import ${JSON.stringify(url)};`], { type: 'text/javascript' });

    return new Worker(URL.createObjectURL(script), { type: 'module' });
}
