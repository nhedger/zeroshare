import { Progress as ProgressBar, Text } from '@fluxui-dev/react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { formatSize } from '../format';

/** How long a transfer runs before it shows its progress, so quick ones don't flash a bar. */
const DELAY = 300;

export function Progress({ label, done, total }: { label: string; done: number; total: number }) {
    const { t } = useTranslation();
    const [shown, setShown] = useState(false);
    useEffect(() => {
        const timer = setTimeout(() => setShown(true), DELAY);
        return () => clearTimeout(timer);
    }, []);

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
        </div>
    );
}
