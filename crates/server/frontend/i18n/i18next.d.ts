import 'i18next';
import type en from './locales/en.json';

// Checks every `t('…')` key against the English text.
declare module 'i18next' {
    interface CustomTypeOptions {
        resources: { translation: typeof en };
    }
}
