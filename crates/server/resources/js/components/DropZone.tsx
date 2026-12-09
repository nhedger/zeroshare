import { Button, Text } from '@fluxui-dev/react';
import { DocumentPlusIcon, FolderPlusIcon } from '@fluxui-dev/react/icons';
import { useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { filesFromDrop, filesFromInput } from '../files';
import type { SourceFile } from '../transfer/messages';

export function DropZone({ onAdd, compact }: { onAdd: (files: SourceFile[]) => void; compact: boolean }) {
    const { t } = useTranslation();
    const files = useRef<HTMLInputElement>(null);
    const folder = useRef<HTMLInputElement>(null);
    const [over, setOver] = useState(false);

    const choose = (input: HTMLInputElement) => {
        onAdd(filesFromInput(input));
        // Lets the same file be chosen again after it's removed.
        input.value = '';
    };

    return (
        <div
            onDragOver={(event) => {
                event.preventDefault();
                setOver(true);
            }}
            onDragLeave={() => setOver(false)}
            onDrop={(event) => {
                event.preventDefault();
                setOver(false);
                void filesFromDrop(event.dataTransfer).then(onAdd);
            }}
            className={`flex flex-wrap items-center justify-center gap-3 rounded-2xl border-2 border-dashed [corner-shape:squircle] px-6 transition-colors ${
                compact ? 'py-5' : 'py-16'
            } ${over ? 'border-accent bg-accent/10' : 'border-zinc-200 dark:border-white/15'}`}
        >
            <Text className={compact ? 'sr-only' : 'w-full text-center'}>{t('dropZone.dropHere')}</Text>
            <Button
                variant={compact ? 'outline' : 'primary'}
                icon={DocumentPlusIcon}
                onClick={() => files.current?.click()}
            >
                {compact ? t('dropZone.addFiles') : t('dropZone.chooseFiles')}
            </Button>
            <Button icon={FolderPlusIcon} onClick={() => folder.current?.click()}>
                {compact ? t('dropZone.addFolder') : t('dropZone.chooseFolder')}
            </Button>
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
        </div>
    );
}
