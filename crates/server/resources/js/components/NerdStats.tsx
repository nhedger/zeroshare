import { Card, Heading, Text } from '@fluxui-dev/react';
import { useTranslation } from 'react-i18next';
import { formatClock, formatNumber, formatSize } from '../format';
import type { UploadStats } from '../transfer/messages';

interface Props {
    /** Bytes a second, recently and since the start. */
    rate: number | null;
    average: number | null;
    elapsed: number;
    secondsLeft: number | null;
    upload: UploadStats | null;
}

/** What a transfer is doing inside, for the curious. N shows and hides it. */
export function NerdStats({ rate, average, elapsed, secondsLeft, upload }: Props) {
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
