import { Button, Card, Heading, Input, Text } from '@fluxui-dev/react';
import { ArrowDownTrayIcon, ArrowPathIcon, TrashIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { ErrorMessage } from '../components/ErrorMessage';
import { FileList } from '../components/FileList';
import { Layout } from '../components/Layout';
import { Progress } from '../components/Progress';
import { countFiles, formatDate, formatSize } from '../format';
import { useFragment, useLeaveWarning, useTransfer } from '../hooks';
import { deleteDropbox } from '../transfer/api';
import type { DropboxUpload } from '../transfer/messages';

export default function DropboxFiles({ id }: { id: string }) {
    const fragment = useFragment();

    if (fragment === '') {
        return (
            <Layout
                title="This link is incomplete"
                intro="The part after the # is missing, and the dropbox can’t be opened without it. Copy the whole link you saved when you created it."
            >
                <Head title="Incomplete link" />
            </Layout>
        );
    }

    return <OpenDropbox key={fragment} id={id} fragment={fragment} />;
}

interface Contents {
    ownerToken: string;
    expiresAt: string;
    notifies: boolean;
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
            <Layout
                title="The dropbox is deleted"
                intro="So is everything that was sent to it, and its links no longer work."
            >
                <Head title="Deleted" />
            </Layout>
        );
    }

    if (state.step === 'unavailable') {
        return (
            <Layout title="This dropbox can’t be opened" intro={state.error}>
                <Head title="Can’t be opened" />
            </Layout>
        );
    }

    if (!contents) {
        return (
            <Layout
                title={needsPassphrase ? 'This dropbox needs its passphrase' : 'Opening your dropbox'}
                intro={needsPassphrase ? 'It’s the one you chose when you created the dropbox.' : undefined}
            >
                <Head title="Your dropbox" />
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
                            label="Passphrase"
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
                            Open dropbox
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
            title="Your dropbox"
            intro={`It takes files until ${formatDate(contents.expiresAt)}, and everything in it is deleted then.${
                contents.notifies ? ' You get an email when something arrives.' : ''
            }`}
        >
            <Head title="Your dropbox" />
            <div className="flex flex-wrap items-center justify-between gap-3">
                <Heading level={2} size="lg">
                    {contents.uploads.length === 0
                        ? 'Nothing has arrived yet'
                        : contents.uploads.length === 1
                          ? '1 upload'
                          : `${contents.uploads.length} uploads`}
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
                    Refresh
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
    const [deleting, setDeleting] = useState<boolean | { error: string }>(false);
    const { files } = upload.manifest;
    const size = files.reduce((total, file) => total + file.size, 0);

    return (
        <Card className="space-y-4">
            <div>
                <Heading level={3}>
                    {countFiles(files.length)}, {formatSize(size)}
                </Heading>
                <Text>Sent {formatDate(upload.createdAt)}</Text>
            </div>
            <FileList files={files} />
            {download?.step === 'downloading' && (
                <Progress
                    label={download.total === 0 ? 'Preparing' : 'Downloading and decrypting'}
                    done={download.done}
                    total={download.total}
                />
            )}
            {download?.step === 'downloaded' && (
                <Text role="status" variant="strong" className="wrap-anywhere">
                    Decrypted and saved as {download.name}.
                </Text>
            )}
            {download?.step === 'failed' && <ErrorMessage>{download.error}</ErrorMessage>}
            {typeof deleting === 'object' && <ErrorMessage>{deleting.error}</ErrorMessage>}
            <div className="flex flex-wrap gap-3">
                {download?.step === 'downloading' ? (
                    <Button onClick={onCancel}>Cancel</Button>
                ) : (
                    <Button variant="primary" icon={ArrowDownTrayIcon} disabled={busy} onClick={onDownload}>
                        {files.length > 1 ? 'Download as ZIP' : 'Download'}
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
                    Delete
                </Button>
            </div>
        </Card>
    );
}

function DeleteDropbox({ onDelete }: { onDelete: () => Promise<void> }) {
    const [state, setState] = useState<'idle' | 'asking' | 'deleting' | { error: string }>('idle');

    if (state === 'idle') {
        return (
            <div className="pt-6">
                <Button variant="subtle" icon={TrashIcon} onClick={() => setState('asking')}>
                    Delete this dropbox
                </Button>
            </div>
        );
    }

    return (
        <Card className="space-y-4">
            <Text variant="strong">
                Delete the dropbox and everything in it? Its links stop working, and this can’t be undone.
            </Text>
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
                    Delete dropbox
                </Button>
                <Button onClick={() => setState('idle')}>Keep it</Button>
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
