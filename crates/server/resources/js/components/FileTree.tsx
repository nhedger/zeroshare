import { Collapsible } from '@base-ui/react/collapsible';
import { Button, Text } from '@fluxui-dev/react';
import { ArrowDownTrayIcon, ChevronRightIcon, DocumentIcon, FolderIcon, XMarkIcon } from '@fluxui-dev/react/icons';
import { type CSSProperties, useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { buildTree, type Folder, pathsIn, type TreeFile } from '../fileTree';
import { formatNumber, formatSize } from '../format';

interface Props {
    files: TreeFile[];
    /** Offers to remove files, or a whole folder's, while they can still be left out. */
    onRemove?: (paths: string[]) => void;
    /** Offers to download each file on its own. */
    onDownload?: (path: string) => void;
    /** Turns the download buttons off, while something downloads. */
    busy?: boolean;
}

/** Long lists would slow the page down, and nobody reads them, so each folder shows this many entries. */
const MAX_SHOWN = 200;

/** Trees with more files than this start with their folders closed. */
const OPEN_UP_TO = 50;

const ROW = 'flex min-h-11 items-center gap-2 border-t border-zinc-900/5 pe-2 dark:border-white/10';

/** Files in their folders, which open and close, with each folder's size and file count. */
export function FileTree({ files, ...actions }: Props) {
    const { t } = useTranslation();
    const tree = useMemo(() => buildTree(files), [files]);
    // Decided once, so that adding files doesn't close what's open.
    const [startOpen] = useState(() => files.length <= OPEN_UP_TO);

    return (
        <div
            className="max-h-80 overflow-y-auto rounded-xl border border-zinc-900/10 bg-white bg-clip-padding text-sm shadow-xs dark:border-white/10 dark:bg-white/10 dark:bg-clip-border dark:shadow-none"
            aria-label={t('fileList.label')}
            role="region"
        >
            {/* Hides the first row's rule, which the border already draws. */}
            <div className="-mt-px">
                <Entries folder={tree} depth={0} startOpen={startOpen} {...actions} />
            </div>
        </div>
    );
}

function Entries({
    folder,
    depth,
    startOpen,
    ...actions
}: { folder: Folder; depth: number; startOpen: boolean } & Omit<Props, 'files'>) {
    const { onRemove, onDownload, busy } = actions;
    const { t } = useTranslation();
    const folders = folder.folders.slice(0, MAX_SHOWN);
    const files = folder.files.slice(0, MAX_SHOWN - folders.length);
    const hidden = folder.folders.length + folder.files.length - folders.length - files.length;
    const indent: CSSProperties = { paddingInlineStart: `${0.75 + depth * 1.25}rem` };

    return (
        <ul role="list">
            {folders.map((entry) => (
                <li key={`${entry.path}/`}>
                    <Collapsible.Root defaultOpen={startOpen}>
                        <div className={ROW} style={indent}>
                            <Collapsible.Trigger className="group flex min-w-0 flex-1 items-center gap-2 self-stretch text-start outline-none focus-visible:underline">
                                <ChevronRightIcon
                                    variant="micro"
                                    className="size-4 shrink-0 text-zinc-400 transition-transform group-data-[panel-open]:rotate-90"
                                />
                                <FolderIcon variant="micro" className="size-4 shrink-0 text-accent-content" />
                                <span className="font-medium wrap-anywhere text-zinc-800 dark:text-white">
                                    {entry.name}
                                </span>
                            </Collapsible.Trigger>
                            <Size>
                                {t('fileList.folder', {
                                    count: entry.count,
                                    n: formatNumber(entry.count),
                                    size: formatSize(entry.size),
                                })}
                            </Size>
                            {/* Keeps sizes in line with the files' download buttons. */}
                            {onDownload && <span className="size-8 shrink-0" aria-hidden="true" />}
                            {onRemove && (
                                <Remove
                                    label={t('fileList.remove', { path: entry.path })}
                                    onClick={() => onRemove(pathsIn(entry))}
                                />
                            )}
                        </div>
                        <Collapsible.Panel>
                            <Entries folder={entry} depth={depth + 1} startOpen={startOpen} {...actions} />
                        </Collapsible.Panel>
                    </Collapsible.Root>
                </li>
            ))}
            {files.map((entry) => (
                <li key={entry.path} className={ROW} style={indent}>
                    {/* Lines a file's icon up with its folder's, past the chevron. */}
                    <span className="size-4 shrink-0" aria-hidden="true" />
                    <DocumentIcon variant="micro" className="size-4 shrink-0 text-zinc-400" />
                    <span className="min-w-0 flex-1 wrap-anywhere text-zinc-800 dark:text-white">{entry.name}</span>
                    <Size>{formatSize(entry.size)}</Size>
                    {onDownload && (
                        <Button
                            variant="subtle"
                            size="sm"
                            square
                            icon={ArrowDownTrayIcon}
                            disabled={busy}
                            aria-label={t('fileList.download', { path: entry.path })}
                            onClick={() => onDownload(entry.path)}
                        />
                    )}
                    {onRemove && (
                        <Remove
                            label={t('fileList.remove', { path: entry.path })}
                            onClick={() => onRemove([entry.path])}
                        />
                    )}
                </li>
            ))}
            {hidden > 0 && (
                <li className={ROW} style={indent}>
                    <Text size="sm">{t('fileList.more', { count: hidden, n: formatNumber(hidden) })}</Text>
                </li>
            )}
        </ul>
    );
}

function Size({ children }: { children: string }) {
    return (
        <Text size="sm" className="shrink-0 whitespace-nowrap tabular-nums">
            {children}
        </Text>
    );
}

function Remove({ label, onClick }: { label: string; onClick: () => void }) {
    return <Button variant="subtle" size="sm" square icon={XMarkIcon} aria-label={label} onClick={onClick} />;
}
