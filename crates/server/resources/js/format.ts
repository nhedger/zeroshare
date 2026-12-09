const UNITS = ['byte', 'kilobyte', 'megabyte', 'gigabyte', 'terabyte'];

export function formatSize(bytes: number): string {
    const power = Math.min(Math.floor(Math.log10(Math.max(bytes, 1)) / 3), UNITS.length - 1);

    return new Intl.NumberFormat(undefined, {
        style: 'unit',
        unit: UNITS[power],
        unitDisplay: power === 0 ? 'long' : 'short',
        maximumFractionDigits: power < 2 ? 0 : 1,
    }).format(bytes / 1000 ** power);
}

/** Formats a limit the way it was configured: 50 GiB, rather than 53.7 GB. */
export function formatLimit(bytes: number): string {
    const gibibytes = bytes / 1024 ** 3;

    return gibibytes >= 1 && Number.isInteger(gibibytes) ? `${gibibytes.toLocaleString()} GiB` : formatSize(bytes);
}

export function formatDate(date: string): string {
    return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(date));
}

export function countFiles(count: number): string {
    return count === 1 ? '1 file' : `${count.toLocaleString()} files`;
}

/** Rounds down to whole days, hours, or minutes. */
export function formatDuration(seconds: number): string {
    const [unit, length] = (
        [
            ['day', 24 * 60 * 60],
            ['hour', 60 * 60],
        ] as const
    ).find(([, length]) => seconds >= length) ?? ['minute', 60];

    return new Intl.NumberFormat(undefined, { style: 'unit', unit, unitDisplay: 'long' }).format(
        Math.floor(seconds / length),
    );
}
