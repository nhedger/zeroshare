import { Progress as ProgressBar, Text } from '@fluxui-dev/react';
import { formatSize } from '../format';

export function Progress({ label, done, total }: { label: string; done: number; total: number }) {
    return (
        <div className="space-y-2">
            <div className="flex justify-between gap-4">
                <Text variant="strong">{label}</Text>
                {total > 0 && (
                    <Text className="tabular-nums">
                        {formatSize(done)} of {formatSize(total)}
                    </Text>
                )}
            </div>
            <ProgressBar aria-label={label} value={total === 0 ? 0 : Math.floor((done / total) * 100)} />
        </div>
    );
}
