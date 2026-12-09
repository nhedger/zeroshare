import { currentLocale, i18next } from './i18n';

const UNITS = ['byte', 'kilobyte', 'megabyte', 'gigabyte', 'terabyte'];

export function formatSize(bytes: number): string {
    const power = Math.min(Math.floor(Math.log10(Math.max(bytes, 1)) / 3), UNITS.length - 1);

    return new Intl.NumberFormat(currentLocale(), {
        style: 'unit',
        unit: UNITS[power],
        unitDisplay: power === 0 ? 'long' : 'short',
        maximumFractionDigits: power < 2 ? 0 : 1,
    }).format(bytes / 1000 ** power);
}

export function formatDate(date: string): string {
    return new Intl.DateTimeFormat(currentLocale(), { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(date));
}

export function formatNumber(number: number): string {
    return number.toLocaleString(currentLocale());
}

export function countFiles(count: number): string {
    return i18next.t('common.files', { count, n: formatNumber(count) });
}

/** Rounds down to whole days, hours, or minutes. */
export function formatDuration(seconds: number): string {
    const [unit, length] = (
        [
            ['day', 24 * 60 * 60],
            ['hour', 60 * 60],
        ] as const
    ).find(([, length]) => seconds >= length) ?? ['minute', 60];

    return new Intl.NumberFormat(currentLocale(), { style: 'unit', unit, unitDisplay: 'long' }).format(
        Math.floor(seconds / length),
    );
}
