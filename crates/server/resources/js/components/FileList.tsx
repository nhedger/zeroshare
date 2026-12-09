import { Button, Item, Text } from '@fluxui-dev/react';
import { XMarkIcon } from '@fluxui-dev/react/icons';
import { useTranslation } from 'react-i18next';
import { formatNumber, formatSize } from '../format';

interface Props {
    files: { path: string; size: number }[];
    onRemove?: (path: string) => void;
}

/** Long lists would slow the page down, and nobody reads them. */
const MAX_SHOWN = 200;

export function FileList({ files, onRemove }: Props) {
    const { t } = useTranslation();

    return (
        <Item.Group role="list" aria-label={t('fileList.label')} className="max-h-80 overflow-y-auto">
            {files.slice(0, MAX_SHOWN).map(({ path, size }) => (
                <Item key={path} role="listitem">
                    <Item.Heading className="wrap-anywhere">{path}</Item.Heading>
                    <Item.Actions>
                        <Text className="whitespace-nowrap tabular-nums">{formatSize(size)}</Text>
                        {onRemove && (
                            <Button
                                variant="subtle"
                                size="sm"
                                square
                                icon={XMarkIcon}
                                aria-label={t('fileList.remove', { path })}
                                onClick={() => onRemove(path)}
                            />
                        )}
                    </Item.Actions>
                </Item>
            ))}
            {files.length > MAX_SHOWN && (
                <Item role="listitem">
                    <Text>
                        {t('fileList.more', {
                            count: files.length - MAX_SHOWN,
                            n: formatNumber(files.length - MAX_SHOWN),
                        })}
                    </Text>
                </Item>
            )}
        </Item.Group>
    );
}
