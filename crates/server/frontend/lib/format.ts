import { currentLocale, i18next } from '../i18n';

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

export function formatDay(date: string): string {
    return new Intl.DateTimeFormat(currentLocale(), { dateStyle: 'medium' }).format(new Date(date));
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

/** Rounds down to a whole percent, so that 100% means done. */
export function formatPercent(done: number, total: number): string {
    const percent = total === 0 ? 0 : Math.floor((done / total) * 100);

    return new Intl.NumberFormat(currentLocale(), { style: 'percent' }).format(percent / 100);
}

/** Rounds up how long a transfer has left, coarser the longer it is. */
export function formatTimeLeft(seconds: number): string {
    const [unit, amount]: ['second' | 'minute' | 'hour', number] =
        seconds < 60
            ? ['second', Math.max(5, Math.ceil(seconds / 5) * 5)]
            : seconds < 90 * 60
              ? ['minute', Math.ceil(seconds / 60)]
              : ['hour', Math.round(seconds / 3600)];

    return new Intl.NumberFormat(currentLocale(), { style: 'unit', unit, unitDisplay: 'long' }).format(amount);
}

/** Minutes and seconds, or hours too, as on a clock. */
export function formatClock(seconds: number): string {
    const whole = Math.max(0, Math.round(seconds));
    const pad = (value: number) => String(value).padStart(2, '0');
    const hours = Math.floor(whole / 3600);
    const minutes = Math.floor((whole % 3600) / 60);

    return hours > 0 ? `${hours}:${pad(minutes)}:${pad(whole % 60)}` : `${minutes}:${pad(whole % 60)}`;
}
