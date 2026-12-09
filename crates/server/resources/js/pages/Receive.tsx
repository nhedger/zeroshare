import { Button, Input, Text } from '@fluxui-dev/react';
import { ArrowDownTrayIcon, TrashIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { ErrorMessage } from '../components/ErrorMessage';
import { FileList } from '../components/FileList';
import { Layout } from '../components/Layout';
import { Progress } from '../components/Progress';
import { countFiles, formatDate, formatSize } from '../format';
import { useFragment, useLeaveWarning, useTransfer } from '../hooks';
import { deleteShare } from '../transfer/api';
import type { Manifest } from '../transfer/messages';

const DELETE_PREFIX = 'delete.';

export default function Receive({ id }: { id: string }) {
    const fragment = useFragment();

    if (fragment === '') {
        return (
            <Layout
                title="This link is incomplete"
                intro="The part after the # is missing, and the files can’t be decrypted without it. Copy the whole link, or ask the sender for it again."
            >
                <Head title="Incomplete link" />
            </Layout>
        );
    }
    if (fragment.startsWith(DELETE_PREFIX)) {
        return <DeleteShare key={fragment} id={id} ownerToken={fragment.slice(DELETE_PREFIX.length)} />;
    }

    return <ReceiveShare key={fragment} id={id} fragment={fragment} />;
}

interface Details {
    manifest: Manifest;
    expiresAt: string;
    downloadsLeft: number | null;
}

type State =
    | { step: 'opening' }
    | { step: 'locked'; error?: string }
    | { step: 'unavailable'; error: string }
    | { step: 'open'; error?: string }
    | { step: 'downloading'; done: number; total: number }
    | { step: 'downloaded'; url: string | null; name: string };

function ReceiveShare({ id, fragment }: { id: string; fragment: string }) {
    const [state, setState] = useState<State>({ step: 'opening' });
    const [details, setDetails] = useState<Details | null>(null);
    const [needsPassphrase, setNeedsPassphrase] = useState(false);
    const [passphrase, setPassphrase] = useState('');
    useLeaveWarning(state.step === 'downloading');

    const run = useTransfer((report) => {
        switch (report.type) {
            case 'passphrase-needed':
                setNeedsPassphrase(true);
                return setState({ step: 'locked' });
            case 'opened':
                setDetails(report);
                return setState({ step: 'open' });
            case 'download-started':
                // The server counts a download when it starts, even if it's cancelled later.
                return setDetails(
                    (current) =>
                        current && { ...current, downloadsLeft: current.downloadsLeft && current.downloadsLeft - 1 },
                );
            case 'progress':
                return setState({ step: 'downloading', done: report.done, total: report.total });
            case 'downloaded': {
                const url = report.file && URL.createObjectURL(report.file);
                if (url) {
                    save(url, report.name);
                }
                return setState({ step: 'downloaded', url, name: report.name });
            }
            case 'cancelled':
                return setState({ step: 'open' });
            case 'failed':
                if (details) {
                    return setState({ step: 'open', error: report.message });
                }
                return setState({ step: needsPassphrase ? 'locked' : 'unavailable', error: report.message });
        }
    });
    useEffect(() => run({ type: 'open', id, fragment, passphrase: null }), [run, id, fragment]);

    if (state.step === 'unavailable') {
        return (
            <Layout title="These files can’t be opened" intro={state.error}>
                <Head title="Can’t be opened" />
            </Layout>
        );
    }

    if (!details) {
        return (
            <Layout
                title={needsPassphrase ? 'These files need a passphrase' : 'Opening the files'}
                intro={needsPassphrase ? 'Ask the sender for it if you don’t have it.' : undefined}
            >
                <Head title="Shared files" />
                {needsPassphrase && (
                    <form
                        className="space-y-6"
                        onSubmit={(event) => {
                            event.preventDefault();
                            setState({ step: 'opening' });
                            run({ type: 'open', id, fragment, passphrase });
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
                            Open files
                        </Button>
                    </form>
                )}
            </Layout>
        );
    }

    const { files } = details.manifest;
    const size = files.reduce((total, file) => total + file.size, 0);

    return (
        <Layout title={`${countFiles(files.length)} shared with you`} intro={describeLimits(details)}>
            <Head title="Shared files" />
            <FileList files={files} />
            {state.step === 'downloading' && (
                <>
                    <Progress
                        label={state.total === 0 ? 'Preparing' : 'Downloading and decrypting'}
                        done={state.done}
                        total={state.total}
                    />
                    <Button onClick={() => run({ type: 'cancel' })}>Cancel</Button>
                </>
            )}
            {state.step === 'open' && (
                <>
                    {state.error && <ErrorMessage>{state.error}</ErrorMessage>}
                    <Button
                        variant="primary"
                        icon={ArrowDownTrayIcon}
                        className="w-full sm:w-auto"
                        onClick={() => {
                            setState({ step: 'downloading', done: 0, total: 0 });
                            run({ type: 'download' });
                        }}
                    >
                        {files.length > 1 ? 'Download as ZIP' : 'Download'} ({formatSize(size)})
                    </Button>
                </>
            )}
            {state.step === 'downloaded' && (
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <Text role="status" variant="strong" className="wrap-anywhere">
                        Decrypted and saved as {state.name}.
                    </Text>
                    {state.url && <SaveAgain url={state.url} name={state.name} />}
                </div>
            )}
        </Layout>
    );
}

function describeLimits({ expiresAt, downloadsLeft }: Details): string {
    const expiry = `Available until ${formatDate(expiresAt)}`;
    if (downloadsLeft === null) {
        return `${expiry}.`;
    }

    if (downloadsLeft === 0) {
        return 'This was the last download that the sender allowed.';
    }

    return downloadsLeft === 1
        ? `${expiry}, for one more download.`
        : `${expiry}, for ${downloadsLeft} more downloads.`;
}

function SaveAgain({ url, name }: { url: string; name: string }) {
    return <Button onClick={() => save(url, name)}>Save again</Button>;
}

function save(url: string, name: string): void {
    const link = document.createElement('a');
    link.href = url;
    link.download = name;
    link.click();
}

function DeleteShare({ id, ownerToken }: { id: string; ownerToken: string }) {
    const [state, setState] = useState<'asking' | 'deleting' | 'deleted' | { error: string }>('asking');

    if (state === 'deleted') {
        return (
            <Layout title="The files are deleted" intro="Their link no longer works.">
                <Head title="Deleted" />
            </Layout>
        );
    }

    return (
        <Layout
            title="Delete these files?"
            intro="The link you shared will stop working. This can’t be undone, and doesn’t affect copies that were already downloaded."
        >
            <Head title="Delete files" />
            {typeof state === 'object' && <ErrorMessage>{state.error}</ErrorMessage>}
            <Button
                variant="danger"
                icon={TrashIcon}
                loading={state === 'deleting'}
                onClick={() => {
                    setState('deleting');
                    deleteShare(id, ownerToken).then(
                        () => setState('deleted'),
                        (error: Error) => setState({ error: error.message }),
                    );
                }}
            >
                Delete files
            </Button>
        </Layout>
    );
}
