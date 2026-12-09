import { Button, Callout, Card, Input, Select, Text } from '@fluxui-dev/react';
import { InboxArrowDownIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import { useState } from 'react';
import { CopyButton } from '../components/CopyButton';
import { ErrorMessage } from '../components/ErrorMessage';
import { Layout } from '../components/Layout';
import { formatDate } from '../format';
import { useTransfer } from '../hooks';
import { defaultLifetime, lifetimes } from '../lifetimes';

interface Props {
    maxExpiry: number;
    needsUploadToken: boolean;
}

interface Created {
    id: string;
    uploadFragment: string;
    ownerFragment: string;
    expiresAt: string;
}

type State = { step: 'choosing'; error?: string } | { step: 'creating' } | { step: 'created'; dropbox: Created };

export default function CreateDropbox({ maxExpiry, needsUploadToken }: Props) {
    const [state, setState] = useState<State>({ step: 'choosing' });
    const [expiresIn, setExpiresIn] = useState(() => defaultLifetime(maxExpiry));
    const [passphrase, setPassphrase] = useState('');
    const [email, setEmail] = useState('');
    const [uploadToken, setUploadToken] = useState('');

    const run = useTransfer((report) => {
        switch (report.type) {
            case 'dropbox-created':
                return setState({ step: 'created', dropbox: report });
            case 'cancelled':
                return setState({ step: 'choosing' });
            case 'failed':
                return setState({ step: 'choosing', error: report.message });
        }
    });

    if (state.step === 'created') {
        return <CreatedDropbox dropbox={state.dropbox} hasPassphrase={passphrase !== ''} notifies={email !== ''} />;
    }

    return (
        <Layout
            title="Receive files with a dropbox"
            intro="Anyone with its link can send you files. They’re encrypted in their browser, and only you can open them."
        >
            <Head title="Create a dropbox" />
            <form
                className="space-y-6"
                onSubmit={(event) => {
                    event.preventDefault();
                    setState({ step: 'creating' });
                    run({
                        type: 'create-dropbox',
                        options: {
                            expiresIn,
                            passphrase: passphrase || null,
                            email: email.trim() || null,
                            uploadToken: uploadToken.trim() || null,
                        },
                    });
                }}
            >
                <Select
                    label="Expires after"
                    descriptionTrailing="Everything sent to it is deleted then too."
                    value={String(expiresIn)}
                    onValueChange={(value) => setExpiresIn(Number(value))}
                >
                    {lifetimes(maxExpiry).map(({ seconds, label }) => (
                        <Select.Option key={seconds} value={seconds}>
                            {label}
                        </Select.Option>
                    ))}
                </Select>
                <Input
                    label="Passphrase"
                    badge="Optional"
                    descriptionTrailing="You’ll need it as well as your private link to open what you receive. Senders don’t."
                    type="password"
                    viewable
                    value={passphrase}
                    autoComplete="new-password"
                    onValueChange={setPassphrase}
                />
                <Input
                    label="Email"
                    badge="Optional"
                    descriptionTrailing="Get a note when something arrives, at most once an hour. This server keeps the address until the dropbox expires."
                    type="email"
                    value={email}
                    autoComplete="email"
                    onValueChange={setEmail}
                />
                {needsUploadToken && (
                    <Input
                        label="Upload token"
                        descriptionTrailing="This server only accepts dropboxes from people who have one."
                        type="password"
                        required
                        value={uploadToken}
                        autoComplete="current-password"
                        onValueChange={setUploadToken}
                    />
                )}
                {state.step === 'choosing' && state.error && <ErrorMessage>{state.error}</ErrorMessage>}
                <Button
                    type="submit"
                    variant="primary"
                    icon={InboxArrowDownIcon}
                    loading={state.step === 'creating'}
                    className="w-full sm:w-auto"
                >
                    Create dropbox
                </Button>
            </form>
        </Layout>
    );
}

function CreatedDropbox({
    dropbox,
    hasPassphrase,
    notifies,
}: {
    dropbox: Created;
    hasPassphrase: boolean;
    notifies: boolean;
}) {
    const base = `${window.location.origin}/d/${dropbox.id}`;
    const uploadLink = `${base}#${dropbox.uploadFragment}`;
    const ownerLink = `${base}/files#${dropbox.ownerFragment}`;

    return (
        <Layout
            title="Your dropbox is ready"
            intro={`It takes files until ${formatDate(dropbox.expiresAt)}, and everything in it is deleted then.${
                notifies ? ' You’ll get an email when something arrives.' : ''
            }`}
        >
            <Head title="Your dropbox is ready" />
            <Card>
                <Text variant="strong">Give this link to the people who send you files</Text>
                <p data-testid="upload-link" className="mt-2 font-mono text-sm wrap-anywhere select-all">
                    {uploadLink}
                </p>
                <div className="mt-5 flex flex-wrap gap-3">
                    <CopyButton variant="primary" label="Copy link for senders" text={uploadLink} />
                </div>
            </Card>
            <Card>
                <Text variant="strong">Keep this link to yourself</Text>
                <p data-testid="owner-link" className="mt-2 font-mono text-sm wrap-anywhere select-all">
                    {ownerLink}
                </p>
                <Text className="mt-3">
                    It opens what you receive{hasPassphrase ? ', together with your passphrase' : ''}. It isn’t stored
                    anywhere else, so save it now: nobody can recover it for you.
                </Text>
                <div className="mt-5 flex flex-wrap gap-3">
                    <CopyButton label="Copy private link" text={ownerLink} />
                    <Button onClick={() => window.location.assign(ownerLink)}>Open dropbox</Button>
                </div>
            </Card>
            <Callout variant="warning">
                Anyone with the private link can open your files. Don’t give it to senders.
            </Callout>
        </Layout>
    );
}
