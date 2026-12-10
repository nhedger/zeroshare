import { Collapsible } from '@base-ui/react/collapsible';
import { Button, Text } from '@fluxui-dev/react';
import { ChevronRightIcon, DocumentIcon, FolderIcon, XMarkIcon } from '@fluxui-dev/react/icons';
import { type CSSProperties, useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { formatNumber, formatSize } from '../lib/format';

interface Props {
    files: TreeFile[];
    /** Offers to remove files, or a whole folder's, while they can still be left out. */
    onRemove?: (paths: string[]) => void;
}

/** Long lists would slow the page down, and nobody reads them, so each folder shows this many entries. */
const MAX_SHOWN = 200;

/** Trees with more files than this start with their folders closed. */
const OPEN_UP_TO = 50;

const ROW = 'flex min-h-11 items-center gap-2 border-t border-zinc-900/5 dark:border-white/10';

/** Files in their folders, which open and close, with each folder's size and file count. */
export function FileTree({ files, ...actions }: Props) {
    const { t } = useTranslation();
    const tree = useMemo(() => buildTree(files), [files]);
    // Decided once, so that adding files doesn't close what's open.
    const [startOpen] = useState(() => files.length <= OPEN_UP_TO);

    return (
        <div
            className="max-h-80 overflow-y-auto rounded-xl border border-zinc-900/10 bg-white bg-clip-padding font-mono text-[13px] shadow-xs dark:border-white/10 dark:bg-white/10 dark:bg-clip-border dark:shadow-none"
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
    const { onRemove } = actions;
    const { t } = useTranslation();
    const folders = folder.folders.slice(0, MAX_SHOWN);
    const files = folder.files.slice(0, MAX_SHOWN - folders.length);
    const hidden = folder.folders.length + folder.files.length - folders.length - files.length;
    const indent: CSSProperties = { paddingInlineStart: `${0.75 + depth * 1.25}rem` };
    // A tree with no folders has no chevrons to line files up past.
    const flat = depth === 0 && folder.folders.length === 0;
    // A remove button brings its own padding; without one, the right edge matches the left.
    const row = `${ROW} ${onRemove ? 'pe-2' : 'pe-3'}`;

    return (
        <ul role="list">
            {folders.map((entry) => (
                <li key={`${entry.path}/`}>
                    <Collapsible.Root defaultOpen={startOpen}>
                        <div className={row} style={indent}>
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
                <li key={entry.path} className={row} style={indent}>
                    {/* Lines a file's icon up with its folder's, past the chevron. */}
                    {!flat && <span className="size-4 shrink-0" aria-hidden="true" />}
                    <DocumentIcon variant="micro" className="size-4 shrink-0 text-zinc-400" />
                    <span className="min-w-0 flex-1 wrap-anywhere text-zinc-800 dark:text-white">{entry.name}</span>
                    <Size>{formatSize(entry.size)}</Size>
                    {onRemove && (
                        <Remove
                            label={t('fileList.remove', { path: entry.path })}
                            onClick={() => onRemove([entry.path])}
                        />
                    )}
                </li>
            ))}
            {hidden > 0 && (
                <li className={row} style={indent}>
                    <Text size="sm" className="font-mono text-[13px]">
                        {t('fileList.more', { count: hidden, n: formatNumber(hidden) })}
                    </Text>
                </li>
            )}
        </ul>
    );
}

function Size({ children }: { children: string }) {
    return (
        <Text size="sm" className="shrink-0 font-mono text-[13px] whitespace-nowrap tabular-nums">
            {children}
        </Text>
    );
}

function Remove({ label, onClick }: { label: string; onClick: () => void }) {
    return <Button variant="subtle" size="sm" square icon={XMarkIcon} aria-label={label} onClick={onClick} />;
}

/** A file to show in a tree, by its path inside the share, such as `photos/2024/beach.jpg`. */
export interface TreeFile {
    path: string;
    size: number;
}

export interface Folder {
    /** Its name, or several joined by `/` where folders hold nothing but one folder each. */
    name: string;
    path: string;
    folders: Folder[];
    files: (TreeFile & { name: string })[];
    /** Bytes and files inside it, at any depth. */
    size: number;
    count: number;
}

const byName = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' }).compare;

/** Sorts files into folders by their paths: folders first, then files, each in natural order. */
export function buildTree(files: TreeFile[]): Folder {
    const root: Folder = { name: '', path: '', folders: [], files: [], size: 0, count: 0 };
    const folders = new Map<string, Folder>([['', root]]);
    for (const file of files) {
        const parts = file.path.split('/');
        let parent = root;
        let path = '';
        for (const name of parts.slice(0, -1)) {
            path = path ? `${path}/${name}` : name;
            let folder = folders.get(path);
            if (!folder) {
                folder = { name, path, folders: [], files: [], size: 0, count: 0 };
                folders.set(path, folder);
                parent.folders.push(folder);
            }
            parent = folder;
        }
        parent.files.push({ ...file, name: parts.at(-1) ?? file.path });
    }

    return finish(root);
}

/** Adds up sizes, sorts, and joins chains of lone folders, as in `a/b/c`. */
function finish(folder: Folder): Folder {
    let current = folder;
    // The root keeps its own name, so a share of one folder still shows it.
    while (current.path !== '' && current.files.length === 0 && current.folders.length === 1) {
        const [only] = current.folders as [Folder];
        current = { ...only, name: `${current.name}/${only.name}` };
    }
    current.folders = current.folders.map(finish).sort((a, b) => byName(a.name, b.name));
    current.files.sort((a, b) => byName(a.name, b.name));
    current.size =
        current.folders.reduce((sum, child) => sum + child.size, 0) +
        current.files.reduce((sum, file) => sum + file.size, 0);
    current.count = current.folders.reduce((sum, child) => sum + child.count, 0) + current.files.length;

    return current;
}

/** Every file's path inside a folder, at any depth. */
export function pathsIn(folder: Folder): string[] {
    return [...folder.files.map((file) => file.path), ...folder.folders.flatMap(pathsIn)];
}
