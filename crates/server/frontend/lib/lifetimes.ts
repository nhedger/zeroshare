import { currentLocale, i18next } from '../i18n';

const HOUR = 60 * 60;
const DAY = 24 * HOUR;
const LIFETIMES = [
    { seconds: HOUR, count: 1, unit: 'hour' },
    { seconds: DAY, count: 1, unit: 'day' },
    { seconds: 7 * DAY, count: 7, unit: 'day' },
    { seconds: 30 * DAY, count: 30, unit: 'day' },
] as const;

/** The lifetimes to offer, up to what the server allows, labelled in the page's language. */
export function lifetimes(maxExpiry: number): { seconds: number; label: string }[] {
    const allowed = LIFETIMES.filter(({ seconds }) => seconds <= maxExpiry).map(({ seconds, count, unit }) => ({
        seconds,
        label: new Intl.NumberFormat(currentLocale(), { style: 'unit', unit, unitDisplay: 'long' }).format(count),
    }));

    return allowed.length > 0 ? allowed : [{ seconds: maxExpiry, label: i18next.t('lifetimes.max') }];
}

/** A week, or the longest the server allows if that's less. */
export function defaultLifetime(maxExpiry: number): number {
    return lifetimes(maxExpiry).findLast(({ seconds }) => seconds <= 7 * DAY)?.seconds ?? maxExpiry;
}
