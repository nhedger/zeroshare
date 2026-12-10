import { Button, Heading, Text } from '@fluxui-dev/react';
import { ArrowDownTrayIcon, DocumentPlusIcon, FolderPlusIcon } from '@fluxui-dev/react/icons';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { formatSize } from '../lib/format';
import type { SourceFile } from '../transfer/messages';

export function DropZone({
    onAdd,
    compact,
    maxSize,
}: {
    onAdd: (files: SourceFile[]) => void;
    compact: boolean;
    /** The most that may be sent at once, in bytes, which the full-size zone mentions. */
    maxSize: number;
}) {
    const { t } = useTranslation();
    const files = useRef<HTMLInputElement>(null);
    const folder = useRef<HTMLInputElement>(null);
    const [over, setOver] = useState(false);
    const add = useRef(onAdd);
    add.current = onAdd;

    useEffect(() => {
        // Entering a child element fires `dragenter` before the parent's `dragleave`, so count them.
        let depth = 0;
        const carriesFiles = (event: DragEvent) => event.dataTransfer?.types.includes('Files') ?? false;

        const enter = (event: DragEvent) => {
            if (carriesFiles(event)) {
                depth += 1;
                setOver(true);
            }
        };
        const leave = (event: DragEvent) => {
            if (carriesFiles(event)) {
                depth = Math.max(0, depth - 1);
                setOver(depth > 0);
            }
        };
        const overPage = (event: DragEvent) => {
            if (carriesFiles(event)) {
                event.preventDefault();
            }
        };
        const drop = (event: DragEvent) => {
            if (!carriesFiles(event) || !event.dataTransfer) {
                return;
            }
            event.preventDefault();
            depth = 0;
            setOver(false);
            void filesFromDrop(event.dataTransfer).then((dropped) => add.current(dropped));
        };

        window.addEventListener('dragenter', enter);
        window.addEventListener('dragleave', leave);
        window.addEventListener('dragover', overPage);
        window.addEventListener('drop', drop);
        return () => {
            window.removeEventListener('dragenter', enter);
            window.removeEventListener('dragleave', leave);
            window.removeEventListener('dragover', overPage);
            window.removeEventListener('drop', drop);
        };
    }, []);

    const choose = (input: HTMLInputElement) => {
        onAdd(filesFromInput(input));
        // Lets the same file be chosen again after it's removed.
        input.value = '';
    };

    return (
        <div
            className={`flex flex-wrap items-center justify-center gap-x-3 rounded-2xl border-2 border-dashed [corner-shape:squircle] px-6 transition-colors ${
                compact ? 'gap-y-3 py-5' : 'gap-y-6 py-16'
            } ${over ? 'border-accent bg-accent/10' : 'border-zinc-200 dark:border-white/15'}`}
        >
            <Text className={compact ? 'sr-only' : 'w-full text-center'}>{t('dropZone.dropHere')}</Text>
            <Button
                variant={compact ? 'outline' : 'primary'}
                icon={DocumentPlusIcon}
                className="rounded-xl [corner-shape:squircle]"
                onClick={() => files.current?.click()}
            >
                {compact ? t('dropZone.addFiles') : t('dropZone.chooseFiles')}
            </Button>
            <Button
                icon={FolderPlusIcon}
                className="rounded-xl [corner-shape:squircle]"
                onClick={() => folder.current?.click()}
            >
                {compact ? t('dropZone.addFolder') : t('dropZone.chooseFolder')}
            </Button>
            {!compact && (
                <Text size="sm" className="w-full text-center">
                    {t('dropZone.maxSize', { size: formatSize(maxSize) })}
                </Text>
            )}
            <input
                ref={files}
                type="file"
                multiple
                hidden
                aria-label={t('dropZone.files')}
                onChange={(event) => choose(event.currentTarget)}
            />
            <input
                ref={folder}
                type="file"
                webkitdirectory=""
                hidden
                aria-label={t('dropZone.folder')}
                onChange={(event) => choose(event.currentTarget)}
            />
            {over && (
                <div className="pointer-events-none fixed inset-0 z-50 bg-white/70 p-3 backdrop-blur-md motion-safe:animate-drop-fade sm:p-5 dark:bg-zinc-900/70">
                    <div className="flex h-full flex-col items-center justify-center gap-5 rounded-[2rem] border-2 border-dashed border-accent bg-[radial-gradient(circle_at_center,color-mix(in_oklab,var(--color-accent)_12%,transparent),transparent_70%)] [corner-shape:squircle] motion-safe:animate-drop-zoom">
                        <div className="flex size-20 items-center justify-center rounded-3xl bg-accent text-accent-foreground shadow-xl shadow-accent/30 [corner-shape:squircle] motion-safe:animate-drop-bob">
                            <ArrowDownTrayIcon className="size-9" />
                        </div>
                        <div className="space-y-1 text-center">
                            <Heading level={2} size="xl">
                                {t('dropZone.dropToAdd')}
                            </Heading>
                            <Text>{t('dropZone.maxSize', { size: formatSize(maxSize) })}</Text>
                        </div>
                    </div>
                </div>
            )}
        </div>
    );
}

/** Lists the files from a file input, which gives paths when a folder was chosen. */
function filesFromInput(input: HTMLInputElement): SourceFile[] {
    return [...(input.files ?? [])].map((file) => ({ path: file.webkitRelativePath || file.name, file }));
}

/** Lists dropped files, including the ones inside dropped folders. */
async function filesFromDrop(data: DataTransfer): Promise<SourceFile[]> {
    // The browser empties `data` after the event, so read all of it before waiting for anything.
    const files = [...data.items].map((item) => {
        const entry = item.webkitGetAsEntry();
        const file = entry ? null : item.getAsFile();

        // Files dragged from some apps aren't on disk, so they have no entry.
        return entry ? filesFromEntry(entry) : Promise.resolve(file ? [{ path: file.name, file }] : []);
    });

    return (await Promise.all(files)).flat();
}

async function filesFromEntry(entry: FileSystemEntry): Promise<SourceFile[]> {
    if (entry.isFile) {
        const file = await new Promise<File>((resolve, reject) => {
            (entry as FileSystemFileEntry).file(resolve, reject);
        });
        return [{ path: entry.fullPath.replace(/^\//, ''), file }];
    }

    const reader = (entry as FileSystemDirectoryEntry).createReader();
    const files: SourceFile[] = [];
    for (;;) {
        // Each call returns only some of the entries, and none at the end.
        const batch = await new Promise<FileSystemEntry[]>((resolve, reject) => {
            reader.readEntries(resolve, reject);
        });
        if (batch.length === 0) {
            return files;
        }
        for (const child of batch) {
            files.push(...(await filesFromEntry(child)));
        }
    }
}

/** Adds files to a list, replacing the ones at the same path. */
export function mergeFiles(current: SourceFile[], added: SourceFile[]): SourceFile[] {
    const files = new Map([...current, ...added].map((source) => [source.path, source]));

    return [...files.values()];
}
