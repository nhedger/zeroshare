import { Button, Card, Input, Select, Text } from '@fluxui-dev/react';
import { LockClosedIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import { useState } from 'react';
import { CopyButton } from '../components/CopyButton';
import { DropZone } from '../components/DropZone';
import { ErrorMessage } from '../components/ErrorMessage';
import { Features } from '../components/Features';
import { FileList } from '../components/FileList';
import { Layout } from '../components/Layout';
import { Progress } from '../components/Progress';
import { mergeFiles } from '../files';
import { countFiles, formatDate, formatLimit, formatSize } from '../format';
import { useLeaveWarning, useTransfer } from '../hooks';
import type { SourceFile } from '../transfer/messages';

interface Props {
    maxSize: number;
    maxExpiry: number;
    needsUploadToken: boolean;
}

interface Sent {
    id: string;
    fragment: string;
    ownerToken: string;
    expiresAt: string;
}

type State =
    | { step: 'choosing'; error?: string }
    | { step: 'sending'; done: number; total: number }
    | { step: 'sent'; share: Sent };

const HOUR = 60 * 60;
const DAY = 24 * HOUR;
const LIFETIMES = [
    { seconds: HOUR, label: '1 hour' },
    { seconds: DAY, label: '1 day' },
    { seconds: 7 * DAY, label: '7 days' },
    { seconds: 30 * DAY, label: '30 days' },
];
const DOWNLOAD_LIMITS = [1, 5, 10, 100];

export default function Send({ maxSize, maxExpiry, needsUploadToken }: Props) {
    const lifetimes = LIFETIMES.filter(({ seconds }) => seconds <= maxExpiry);
    if (lifetimes.length === 0) {
        lifetimes.push({ seconds: maxExpiry, label: 'As long as this server allows' });
    }

    const [state, setState] = useState<State>({ step: 'choosing' });
    const [files, setFiles] = useState<SourceFile[]>([]);
    const [expiresIn, setExpiresIn] = useState(
        () => lifetimes.findLast(({ seconds }) => seconds <= 7 * DAY)?.seconds ?? maxExpiry,
    );
    const [maxDownloads, setMaxDownloads] = useState<number | null>(null);
    const [passphrase, setPassphrase] = useState('');
    const [uploadToken, setUploadToken] = useState('');
    useLeaveWarning(state.step === 'sending');

    const run = useTransfer((report) => {
        switch (report.type) {
            case 'progress':
                return setState({ step: 'sending', done: report.done, total: report.total });
            case 'sent':
                return setState({ step: 'sent', share: report });
            case 'cancelled':
                return setState({ step: 'choosing' });
            case 'failed':
                return setState({ step: 'choosing', error: report.message });
        }
    });

    const size = files.reduce((total, { file }) => total + file.size, 0);
    const tooLarge = size > maxSize;

    const submit = () => {
        setState({ step: 'sending', done: 0, total: 0 });
        run({
            type: 'send',
            options: {
                files,
                expiresIn,
                maxDownloads,
                passphrase: passphrase || null,
                uploadToken: uploadToken.trim() || null,
            },
        });
    };

    const startOver = () => {
        setFiles([]);
        setPassphrase('');
        setState({ step: 'choosing' });
    };

    if (state.step === 'sent') {
        return <SentShare share={state.share} hasPassphrase={passphrase !== ''} onStartOver={startOver} />;
    }

    if (state.step === 'sending') {
        return (
            <Layout title={`Sending ${countFiles(files.length)}`} intro="Keep this page open until it’s done.">
                <Head title="Sending" />
                <Progress
                    label={state.total === 0 ? 'Preparing' : 'Encrypting and uploading'}
                    done={state.done}
                    total={state.total}
                />
                <Button onClick={() => run({ type: 'cancel' })}>Cancel</Button>
            </Layout>
        );
    }

    return (
        <Layout
            title="Send files that only the recipient can open"
            intro="They’re encrypted in your browser before they’re uploaded. The key is in the link you share, and this server never sees it."
        >
            <Head title="" />
            <form
                className="space-y-6"
                onSubmit={(event) => {
                    event.preventDefault();
                    submit();
                }}
            >
                {files.length > 0 && (
                    <FileList
                        files={files.map(({ path, file }) => ({ path, size: file.size }))}
                        onRemove={(path) => setFiles(files.filter((source) => source.path !== path))}
                    />
                )}
                <DropZone
                    compact={files.length > 0}
                    onAdd={(added) => setFiles((current) => mergeFiles(current, added))}
                />

                {files.length > 0 && (
                    <>
                        <div className="grid gap-6 sm:grid-cols-2">
                            <Select
                                label="Expires after"
                                value={String(expiresIn)}
                                onValueChange={(value) => setExpiresIn(Number(value))}
                            >
                                {lifetimes.map(({ seconds, label }) => (
                                    <Select.Option key={seconds} value={seconds}>
                                        {label}
                                    </Select.Option>
                                ))}
                            </Select>
                            <Select
                                label="Download limit"
                                value={String(maxDownloads ?? '')}
                                onValueChange={(value) => setMaxDownloads(Number(value) || null)}
                            >
                                <Select.Option value="">No limit</Select.Option>
                                {DOWNLOAD_LIMITS.map((limit) => (
                                    <Select.Option key={limit} value={limit}>
                                        {limit === 1 ? '1 download' : `${limit} downloads`}
                                    </Select.Option>
                                ))}
                            </Select>
                        </div>
                        <Input
                            label="Passphrase"
                            badge="Optional"
                            descriptionTrailing="Recipients need it as well as the link. Send it to them separately."
                            value={passphrase}
                            autoComplete="off"
                            autoCapitalize="none"
                            spellCheck={false}
                            onValueChange={setPassphrase}
                        />
                        {needsUploadToken && (
                            <Input
                                label="Upload token"
                                descriptionTrailing="This server only accepts files from people who have one."
                                type="password"
                                required
                                value={uploadToken}
                                autoComplete="current-password"
                                onValueChange={setUploadToken}
                            />
                        )}
                        {tooLarge && (
                            <ErrorMessage>
                                These files add up to {formatSize(size)}. This server accepts up to{' '}
                                {formatLimit(maxSize)} at a time.
                            </ErrorMessage>
                        )}
                        {state.error && <ErrorMessage>{state.error}</ErrorMessage>}
                        <Button
                            type="submit"
                            variant="primary"
                            icon={LockClosedIcon}
                            disabled={tooLarge}
                            className="w-full sm:w-auto"
                        >
                            Send {countFiles(files.length)} ({formatSize(size)})
                        </Button>
                    </>
                )}
            </form>
            {files.length === 0 && <Features maxSize={maxSize} maxExpiry={maxExpiry} />}
        </Layout>
    );
}

function SentShare({
    share,
    hasPassphrase,
    onStartOver,
}: {
    share: Sent;
    hasPassphrase: boolean;
    onStartOver: () => void;
}) {
    const address = `${window.location.origin}/s/${share.id}`;

    return (
        <Layout
            title="Your link is ready"
            intro={`It works until ${formatDate(share.expiresAt)}. ${
                hasPassphrase
                    ? 'Anyone with the link and the passphrase can open the files.'
                    : 'Anyone with the link can open the files.'
            }`}
        >
            <Head title="Your link is ready" />
            <Card>
                <p data-testid="share-link" className="font-mono text-sm wrap-anywhere select-all">
                    {address}
                    <span className="rounded bg-accent/10 text-accent-content">#{share.fragment}</span>
                </p>
                <Text className="mt-3">
                    The highlighted part is the key. It isn’t stored anywhere else, so keep the whole link: nobody can
                    recover it for you.
                </Text>
                <div className="mt-5 flex flex-wrap gap-3">
                    <CopyButton variant="primary" label="Copy link" text={`${address}#${share.fragment}`} />
                    <Button onClick={onStartOver}>Send more files</Button>
                </div>
            </Card>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <Text>To delete the files early, save the delete link for yourself.</Text>
                <CopyButton label="Copy delete link" text={`${address}#delete.${share.ownerToken}`} />
            </div>
        </Layout>
    );
}
