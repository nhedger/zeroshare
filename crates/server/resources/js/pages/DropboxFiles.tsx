import { Button, Card, Heading, Input, Text } from '@fluxui-dev/react';
import { ArrowDownTrayIcon, ArrowPathIcon, TrashIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { ErrorMessage } from '../components/ErrorMessage';
import { FileList } from '../components/FileList';
import { Layout } from '../components/Layout';
import { Progress } from '../components/Progress';
import { countFiles, formatDate, formatSize } from '../format';
import { useFragment, useLeaveWarning, useTransfer } from '../hooks';
import { deleteDropbox } from '../transfer/api';
import type { DropboxUpload } from '../transfer/messages';

export default function DropboxFiles({ id }: { id: string }) {
    const { t } = useTranslation();
    const fragment = useFragment();

    if (fragment === '') {
        return (
            <Layout title={t('common.linkIncomplete')} intro={t('dropboxFiles.incompleteIntro')}>
                <Head title={t('common.incompleteLink')} />
            </Layout>
        );
    }

    return <OpenDropbox key={fragment} id={id} fragment={fragment} />;
}

interface Contents {
    ownerToken: string;
    expiresAt: string;
    notifies: boolean;
    /** The owner's title, which isn't encrypted. */
    title: string | null;
    uploads: DropboxUpload[];
}

type State =
    | { step: 'opening' }
    | { step: 'locked'; error?: string }
    | { step: 'unavailable'; error: string }
    | { step: 'open' }
    | { step: 'deleted' };

type Download =
    | { upload: string; step: 'downloading'; done: number; total: number }
    | { upload: string; step: 'downloaded'; name: string }
    | { upload: string; step: 'failed'; error: string };

function OpenDropbox({ id, fragment }: { id: string; fragment: string }) {
    const { t } = useTranslation();
    const [state, setState] = useState<State>({ step: 'opening' });
    const [contents, setContents] = useState<Contents | null>(null);
    const [download, setDownload] = useState<Download | null>(null);
    const [needsPassphrase, setNeedsPassphrase] = useState(false);
    const [passphrase, setPassphrase] = useState('');
    const downloading = download?.step === 'downloading';
    useLeaveWarning(downloading);

    const run = useTransfer((report) => {
        switch (report.type) {
            case 'passphrase-needed':
                setNeedsPassphrase(true);
                return setState({ step: 'locked' });
            case 'dropbox-opened':
                setContents(report);
                return setState({ step: 'open' });
            case 'opened':
                // An upload's share is open, so its download can start.
                return run({ type: 'download' });
            case 'progress':
                return setDownload(
                    (current) => current && { ...current, step: 'downloading', done: report.done, total: report.total },
                );
            case 'downloaded':
                if (report.file) {
                    save(URL.createObjectURL(report.file), report.name);
                }
                return setDownload(
                    (current) => current && { upload: current.upload, step: 'downloaded', name: report.name },
                );
            case 'cancelled':
                return setDownload(null);
            case 'failed':
                if (download) {
                    return setDownload({ upload: download.upload, step: 'failed', error: report.message });
                }
                if (contents) {
                    return setState({ step: 'open' });
                }
                return setState({ step: needsPassphrase ? 'locked' : 'unavailable', error: report.message });
        }
    });
    const refresh = (withPassphrase: string | null) =>
        run({ type: 'open-dropbox', id, fragment, passphrase: withPassphrase });
    useEffect(() => run({ type: 'open-dropbox', id, fragment, passphrase: null }), [run, id, fragment]);

    if (state.step === 'deleted') {
        return (
            <Layout title={t('dropboxFiles.deletedTitle')} intro={t('dropboxFiles.deletedIntro')}>
                <Head title={t('common.deleted')} />
            </Layout>
        );
    }

    if (state.step === 'unavailable') {
        return (
            <Layout title={t('dropboxFiles.unavailableTitle')} intro={state.error}>
                <Head title={t('common.cantBeOpened')} />
            </Layout>
        );
    }

    if (!contents) {
        return (
            <Layout
                title={needsPassphrase ? t('dropboxFiles.needsPassphrase') : t('dropboxFiles.opening')}
                intro={needsPassphrase ? t('dropboxFiles.passphraseHint') : undefined}
            >
                <Head title={t('dropboxFiles.title')} />
                {needsPassphrase && (
                    <form
                        className="space-y-6"
                        onSubmit={(event) => {
                            event.preventDefault();
                            setState({ step: 'opening' });
                            refresh(passphrase);
                        }}
                    >
                        <Input
                            label={t('common.passphrase')}
                            type="password"
                            viewable
                            required
                            autoFocus
                            autoComplete="off"
                            value={passphrase}
                            onValueChange={setPassphrase}
                            error={state.step === 'locked' ? state.error : undefined}
                        />
                        <Button type="submit" variant="primary" loading={state.step === 'opening'}>
                            {t('common.openDropbox')}
                        </Button>
                    </form>
                )}
            </Layout>
        );
    }

    const removeUpload = async (upload: string) => {
        await deleteDropbox(id, contents.ownerToken, upload);
        setContents({ ...contents, uploads: contents.uploads.filter((item) => item.id !== upload) });
    };

    return (
        <Layout
            title={contents.title ?? t('dropboxFiles.title')}
            intro={t(contents.notifies ? 'dropboxFiles.introWithEmail' : 'dropboxFiles.intro', {
                date: formatDate(contents.expiresAt),
            })}
        >
            <Head title={t('dropboxFiles.title')} />
            <div className="flex flex-wrap items-center justify-between gap-3">
                <Heading level={2} size="lg">
                    {contents.uploads.length === 0
                        ? t('dropboxFiles.nothingYet')
                        : t('dropboxFiles.uploads', { count: contents.uploads.length })}
                </Heading>
                <Button
                    icon={ArrowPathIcon}
                    disabled={downloading}
                    loading={state.step === 'opening'}
                    onClick={() => {
                        setDownload(null);
                        setState({ step: 'opening' });
                        refresh(passphrase || null);
                    }}
                >
                    {t('dropboxFiles.refresh')}
                </Button>
            </div>
            {[...contents.uploads].reverse().map((upload) => (
                <UploadCard
                    key={upload.id}
                    upload={upload}
                    download={download?.upload === upload.id ? download : null}
                    busy={downloading}
                    onDownload={() => {
                        setDownload({ upload: upload.id, step: 'downloading', done: 0, total: 0 });
                        run({ type: 'open', id: upload.id, fragment: upload.fragment, passphrase: null });
                    }}
                    onCancel={() => run({ type: 'cancel' })}
                    onDelete={() => removeUpload(upload.id)}
                />
            ))}
            <DeleteDropbox
                onDelete={async () => {
                    await deleteDropbox(id, contents.ownerToken);
                    setState({ step: 'deleted' });
                }}
            />
        </Layout>
    );
}

function UploadCard({
    upload,
    download,
    busy,
    onDownload,
    onCancel,
    onDelete,
}: {
    upload: DropboxUpload;
    download: Download | null;
    busy: boolean;
    onDownload: () => void;
    onCancel: () => void;
    onDelete: () => Promise<void>;
}) {
    const { t } = useTranslation();
    const [deleting, setDeleting] = useState<boolean | { error: string }>(false);
    const { files } = upload.manifest;
    const size = files.reduce((total, file) => total + file.size, 0);

    return (
        <Card className="space-y-4">
            <div>
                <Heading level={3}>
                    {t('dropboxFiles.uploadHeading', { files: countFiles(files.length), size: formatSize(size) })}
                </Heading>
                <Text>{t('dropboxFiles.sentAt', { date: formatDate(upload.createdAt) })}</Text>
            </div>
            <FileList files={files} />
            {download?.step === 'downloading' && (
                <Progress
                    label={download.total === 0 ? t('common.preparing') : t('common.downloadingAndDecrypting')}
                    done={download.done}
                    total={download.total}
                />
            )}
            {download?.step === 'downloaded' && (
                <Text role="status" variant="strong" className="wrap-anywhere">
                    {t('common.savedAs', { name: download.name })}
                </Text>
            )}
            {download?.step === 'failed' && <ErrorMessage>{download.error}</ErrorMessage>}
            {typeof deleting === 'object' && <ErrorMessage>{deleting.error}</ErrorMessage>}
            <div className="flex flex-wrap gap-3">
                {download?.step === 'downloading' ? (
                    <Button onClick={onCancel}>{t('common.cancel')}</Button>
                ) : (
                    <Button variant="primary" icon={ArrowDownTrayIcon} disabled={busy} onClick={onDownload}>
                        {files.length > 1 ? t('common.downloadAsZip') : t('common.download')}
                    </Button>
                )}
                <Button
                    variant="subtle"
                    icon={TrashIcon}
                    disabled={download?.step === 'downloading'}
                    loading={deleting === true}
                    onClick={() => {
                        setDeleting(true);
                        onDelete().catch((error: Error) => setDeleting({ error: error.message }));
                    }}
                >
                    {t('common.delete')}
                </Button>
            </div>
        </Card>
    );
}

function DeleteDropbox({ onDelete }: { onDelete: () => Promise<void> }) {
    const { t } = useTranslation();
    const [state, setState] = useState<'idle' | 'asking' | 'deleting' | { error: string }>('idle');

    if (state === 'idle') {
        return (
            <div className="pt-6">
                <Button variant="subtle" icon={TrashIcon} onClick={() => setState('asking')}>
                    {t('dropboxFiles.deleteDropbox')}
                </Button>
            </div>
        );
    }

    return (
        <Card className="space-y-4">
            <Text variant="strong">{t('dropboxFiles.confirmDelete')}</Text>
            {typeof state === 'object' && <ErrorMessage>{state.error}</ErrorMessage>}
            <div className="flex flex-wrap gap-3">
                <Button
                    variant="danger"
                    icon={TrashIcon}
                    loading={state === 'deleting'}
                    onClick={() => {
                        setState('deleting');
                        onDelete().catch((error: Error) => setState({ error: error.message }));
                    }}
                >
                    {t('dropboxFiles.deleteButton')}
                </Button>
                <Button onClick={() => setState('idle')}>{t('dropboxFiles.keep')}</Button>
            </div>
        </Card>
    );
}

function save(url: string, name: string): void {
    const link = document.createElement('a');
    link.href = url;
    link.download = name;
    link.click();
}
