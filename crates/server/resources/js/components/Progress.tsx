import { Progress as ProgressBar, Text } from '@fluxui-dev/react';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Eta } from '../eta';
import { formatPercent, formatSize, formatTimeLeft } from '../format';
import { useNerdMode } from '../nerd';
import { setUploadStats, useUploadStats } from '../transfer/stats';
import { NerdStats } from './NerdStats';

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
