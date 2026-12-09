const HOUR = 60 * 60;
const DAY = 24 * HOUR;
const LIFETIMES = [
    { seconds: HOUR, label: '1 hour' },
    { seconds: DAY, label: '1 day' },
    { seconds: 7 * DAY, label: '7 days' },
    { seconds: 30 * DAY, label: '30 days' },
];

/** The lifetimes to offer, up to what the server allows. */
export function lifetimes(maxExpiry: number): { seconds: number; label: string }[] {
    const allowed = LIFETIMES.filter(({ seconds }) => seconds <= maxExpiry);

    return allowed.length > 0 ? allowed : [{ seconds: maxExpiry, label: 'As long as this server allows' }];
}

/** A week, or the longest the server allows if that's less. */
export function defaultLifetime(maxExpiry: number): number {
    return lifetimes(maxExpiry).findLast(({ seconds }) => seconds <= 7 * DAY)?.seconds ?? maxExpiry;
}
