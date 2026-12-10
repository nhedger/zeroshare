import { Card, Heading, Progress as ProgressBar, Text } from '@fluxui-dev/react';
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';
import { useTranslation } from 'react-i18next';
import { formatClock, formatNumber, formatPercent, formatSize, formatTimeLeft } from '../lib/format';
import type { UploadStats } from '../transfer/messages';
import { setUploadStats, useUploadStats } from '../transfer/client';

/** How long a transfer runs before it shows its progress, so quick ones don't flash a bar. */
const DELAY = 300;
/** How often the time left changes, so that it doesn't flicker with every part. */
const ETA_INTERVAL = 1000;
/** Below this, a countdown would only flicker. */
const ALMOST_DONE_SECONDS = 5;

export function Progress({ label, done, total }: { label: string; done: number; total: number }) {
    const { t } = useTranslation();
    const [shown, setShown] = useState(false);
    useEffect(() => {
        const timer = setTimeout(() => setShown(true), DELAY);
        return () => clearTimeout(timer);
    }, []);

    const eta = useRef(new Eta());
    const started = useRef(performance.now());
    const latest = useRef({ done, total });
    latest.current = { done, total };
    useEffect(() => {
        eta.current.update(done, performance.now());
    }, [done]);
    const [timing, setTiming] = useState({
        secondsLeft: null as number | null,
        rate: null as number | null,
        elapsed: 0,
    });
    useEffect(() => {
        // A new transfer, whose stats come in once it starts uploading.
        setUploadStats(null);
        const timer = setInterval(() => {
            const { done, total } = latest.current;
            setTiming({
                secondsLeft: done >= total ? null : eta.current.secondsLeft(total),
                rate: eta.current.rate(),
                elapsed: (performance.now() - started.current) / 1000,
            });
        }, ETA_INTERVAL);
        return () => clearInterval(timer);
    }, []);
    const { secondsLeft } = timing;
    const nerd = useNerdMode();
    const upload = useUploadStats();

    // Hidden rather than left out, so that the page doesn't move when it appears.
    return (
        <div className={`space-y-2 ${shown ? '' : 'invisible'}`} aria-hidden={!shown}>
            <div className="flex justify-between gap-4">
                <Text variant="strong">{label}</Text>
                {total > 0 && (
                    <Text className="tabular-nums">
                        {t('progress.amount', { done: formatSize(done), total: formatSize(total) })}
                    </Text>
                )}
            </div>
            <ProgressBar aria-label={label} value={total === 0 ? 0 : Math.floor((done / total) * 100)} />
            {total > 0 && (
                <div className="flex justify-between gap-4">
                    <Text size="sm" className="tabular-nums">
                        {formatPercent(done, total)}
                    </Text>
                    {secondsLeft !== null && (
                        <Text size="sm" className="tabular-nums">
                            {secondsLeft < ALMOST_DONE_SECONDS
                                ? t('progress.almostDone')
                                : t('progress.timeLeft', { time: formatTimeLeft(secondsLeft) })}
                        </Text>
                    )}
                </div>
            )}
            {nerd && (
                <NerdStats
                    rate={timing.rate}
                    average={timing.elapsed > 0 ? done / timing.elapsed : null}
                    elapsed={timing.elapsed}
                    secondsLeft={secondsLeft}
                    upload={upload}
                />
            )}
        </div>
    );
}

/** How much recent progress the speed is measured over, so that it follows changes but not noise. */
const WINDOW_MS = 5000;
/** How long progress must run before an estimate means anything. */
const MIN_SPAN_MS = 2000;

/** Estimates how long a transfer has left from its recent speed. */
export class Eta {
    private samples: { time: number; done: number }[] = [];

    update(done: number, now: number): void {
        const last = this.samples.at(-1);
        if (last && done < last.done) {
            this.samples = [];
        }
        this.samples.push({ time: now, done });
        // Keep the oldest sample that still covers the whole window.
        while (this.samples.length > 2 && (this.samples[1]?.time ?? now) <= now - WINDOW_MS) {
            this.samples.shift();
        }
    }

    /** Bytes a second over the recent window, or null until there's enough progress to go on. */
    rate(): number | null {
        const first = this.samples[0];
        const last = this.samples.at(-1);
        if (!first || !last || last.time - first.time < MIN_SPAN_MS) {
            return null;
        }

        return ((last.done - first.done) / (last.time - first.time)) * 1000;
    }

    /** Seconds left, or null until there's enough progress to go on. */
    secondsLeft(total: number): number | null {
        const perSecond = this.rate();
        const done = this.samples.at(-1)?.done ?? 0;

        return perSecond !== null && perSecond > 0 ? Math.max(0, total - done) / perSecond : null;
    }
}

const STORED = 'zeroshare.nerd-mode';

// Tests load this file without a page.
const inPage = 'window' in globalThis;
let on = inPage && localStorage.getItem(STORED) === 'on';
const listeners = new Set<() => void>();

// One listener for the whole page, so that N works before a transfer starts too.
globalThis.window?.addEventListener('keydown', (event) => {
    if (event.key.toLowerCase() !== 'n' || event.repeat || event.metaKey || event.ctrlKey || event.altKey) {
        return;
    }
    const target = event.target;
    if (target instanceof HTMLElement && (target.isContentEditable || target.closest('input, textarea, select'))) {
        return;
    }
    on = !on;
    localStorage.setItem(STORED, on ? 'on' : 'off');
    for (const listener of listeners) {
        listener();
    }
});

/** Whether nerd mode is on. N toggles it, except while typing, and it's remembered. */
function useNerdMode(): boolean {
    return useSyncExternalStore(
        (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        () => on,
    );
}

interface Props {
    /** Bytes a second, recently and since the start. */
    rate: number | null;
    average: number | null;
    elapsed: number;
    secondsLeft: number | null;
    upload: UploadStats | null;
}

/** What a transfer is doing inside, for the curious. N shows and hides it. */
function NerdStats({ rate, average, elapsed, secondsLeft, upload }: Props) {
    const { t } = useTranslation();
    const speed = (bytes: number | null) => (bytes === null ? '…' : formatSize(bytes));
    const rows: [string, string][] = [
        [t('progress.nerd.speed'), t('progress.nerd.speedValue', { now: speed(rate), average: speed(average) })],
        [t('progress.nerd.elapsed'), formatClock(elapsed)],
        [t('progress.nerd.timeLeft'), secondsLeft === null ? '…' : formatClock(secondsLeft)],
    ];
    if (upload) {
        rows.push(
            [
                t('progress.nerd.connections'),
                t('progress.nerd.connectionsValue', {
                    active: upload.uploading,
                    limit: upload.connections,
                    max: upload.maxConnections,
                }),
            ],
            [
                t('progress.nerd.encryption'),
                upload.sealingHere
                    ? t('progress.nerd.encryptionHere', { parts: upload.sealing })
                    : t('progress.nerd.encryptionHelpers', {
                          parts: upload.sealing,
                          helpers: upload.helpers,
                          max: upload.maxHelpers,
                      }),
            ],
            [
                t('progress.nerd.parts'),
                t('progress.nerd.partsValue', {
                    done: formatNumber(upload.partsDone),
                    total: formatNumber(upload.partsTotal),
                    size: formatSize(upload.partSize),
                }),
            ],
            [t('progress.nerd.retries'), formatNumber(upload.retries)],
        );
    }

    return (
        <Card size="sm" className="space-y-3">
            <div className="flex items-baseline justify-between gap-4">
                <Heading size="base">{t('progress.nerd.title')}</Heading>
                <Text size="sm">{t('progress.nerd.hide')}</Text>
            </div>
            <dl className="grid grid-cols-[auto_1fr] gap-x-6 gap-y-1">
                {rows.map(([label, value]) => (
                    <div key={label} className="contents">
                        <dt>
                            <Text size="sm">{label}</Text>
                        </dt>
                        <dd>
                            <Text size="sm" variant="strong" className="font-mono tabular-nums">
                                {value}
                            </Text>
                        </dd>
                    </div>
                ))}
            </dl>
        </Card>
    );
}
