import { startI18n } from './i18n';

// Transfer code builds its error messages with i18next, which pages and the worker start first.
await startI18n('en');
