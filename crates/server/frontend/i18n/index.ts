import i18next from 'i18next';
import resourcesToBackend from 'i18next-resources-to-backend';

/** The languages on offer, each named in itself. The server's `src/locale` offers the same ones. */
export const LOCALES = [
    { code: 'en', name: 'English' },
    { code: 'fr', name: 'Français' },
    { code: 'de', name: 'Deutsch' },
    { code: 'es', name: 'Español' },
    { code: 'it', name: 'Italiano' },
] as const;

export type Locale = (typeof LOCALES)[number]['code'];

export function isLocale(code: unknown): code is Locale {
    return LOCALES.some((offered) => offered.code === code);
}

/**
 * Starts i18next in `code`'s language, or English. Pages also bind it to React, with
 * `initReactI18next`; the transfer worker uses it as it is. Each language is its own chunk, so a
 * page loads only the one it shows.
 */
export async function startI18n(code: unknown, plugins: Parameters<typeof i18next.use>[0][] = []): Promise<void> {
    for (const plugin of plugins) {
        i18next.use(plugin);
    }
    await i18next.use(resourcesToBackend((language: string) => import(`./locales/${language}.json`))).init({
        lng: isLocale(code) ? code : 'en',
        fallbackLng: 'en',
        supportedLngs: LOCALES.map(({ code }) => code),
        // React escapes what it renders, and nothing here is written into HTML.
        interpolation: { escapeValue: false },
        react: { useSuspense: false },
    });
}

/** A page's address in a language: English pages have no prefix, and others start with the language's code. */
export function localize(page: string, locale: Locale = currentLocale()): string {
    if (locale === 'en') {
        return page;
    }

    return page === '/' ? `/${locale}` : `/${locale}${page}`;
}

/** The current language, which also formats numbers and dates. */
export function currentLocale(): Locale {
    const language = i18next.resolvedLanguage;

    return isLocale(language) ? language : 'en';
}

export { i18next };
