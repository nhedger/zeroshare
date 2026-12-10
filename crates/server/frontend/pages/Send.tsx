import { Button, Callout, Card, Input, Link, Select, Text, Tooltip } from '@fluxui-dev/react';
import { BellIcon, LockClosedIcon, SparklesIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { Trans, useTranslation } from 'react-i18next';
import { CopyButton } from '../components/CopyButton';
import { DropZone } from '../components/DropZone';
import { ErrorMessage } from '../components/ErrorMessage';
import { Features } from '../components/Features';
import { FileTree } from '../components/FileTree';
import { Layout } from '../components/Layout';
import { Progress } from '../components/Progress';
import { mergeFiles } from '../components/DropZone';
import { formatDate, formatNumber, formatSize } from '../lib/format';
import { remember } from '../lib/history';
import { generatePassphrase } from '../lib/passphrase';
import { useFragment, useLeaveWarning, useTransfer } from '../lib/hooks';
import { defaultLifetime, lifetimes } from '../lib/lifetimes';
import { type Limits, type Sending, useShared } from '../lib/shared';
import type { SourceFile } from '../transfer/messages';
import { SignInForMore } from '../components/SignInForMore';
import { SignInPrompt } from '../components/SignInPrompt';
import { localize } from '../i18n';

interface Props {
    maxSize: number;
    maxExpiry: number;
    /** An account's limits, for a guest where signing in would raise theirs. */
    accountLimits?: Limits | null;
    /** Missing on a dropbox's page, which anyone may send to. */
    sending?: Sending;
    /** Sends to this dropbox, whose address is in the link's fragment, instead of making a link. */
    dropbox?: string;
}

interface Sent {
    id: string;
    fragment: string;
    ownerToken: string;
    expiresAt: string;
    notifies: boolean;
    emailPending: boolean;
}

type State =
    | { step: 'choosing'; error?: string }
    | { step: 'sending'; done: number; total: number }
    | { step: 'sent'; share: Sent };

const DOWNLOAD_LIMITS = [1, 5, 10, 100];

export default function Send(props: Props) {
    const { t } = useTranslation();
    const fragment = useFragment();
    if (props.dropbox !== undefined && fragment === '') {
        return (
            <Layout title={t('common.linkIncomplete')} intro={t('send.incompleteIntro')}>
                <Head title={t('common.incompleteLink')} />
            </Layout>
        );
    }

    return <SendFiles key={fragment} {...props} fragment={fragment} />;
}

function SendFiles({ maxSize, maxExpiry, accountLimits, sending, dropbox, fragment }: Props & { fragment: string }) {
    const { t } = useTranslation();
    const toDropbox = dropbox !== undefined;
    const { accounts, user } = useShared();
    const pass = sending?.pass ?? null;
    const needsUploadToken = pass === null && (sending?.needsUploadToken ?? false);
    const blocked = pass === null && (sending?.needsAccount ?? false) && !needsUploadToken;

    const [state, setState] = useState<State>({ step: 'choosing' });
    const [files, setFiles] = useState<SourceFile[]>([]);
    const [expiresIn, setExpiresIn] = useState(() => defaultLifetime(maxExpiry));
    const [maxDownloads, setMaxDownloads] = useState<number | null>(null);
    const [passphrase, setPassphrase] = useState('');
    const [title, setTitle] = useState('');
    const [email, setEmail] = useState('');
    const [uploadToken, setUploadToken] = useState('');
    const [dropboxTitle, setDropboxTitle] = useState<string | null>(null);
    useLeaveWarning(state.step === 'sending');

    const run = useTransfer((report) => {
        switch (report.type) {
            case 'progress':
                return setState({ step: 'sending', done: report.done, total: report.total });
            case 'sent':
                remember({
                    id: report.id,
                    title: title.trim() || undefined,
                    link: toDropbox ? undefined : `${window.location.origin}/s/${report.id}#${report.fragment}`,
                    deleteLink: `${window.location.origin}/s/${report.id}#delete.${report.ownerToken}`,
                    paths: files.map(({ path }) => path),
                    size: files.reduce((total, { file }) => total + file.size, 0),
                    sentAt: new Date().toISOString(),
                    expiresAt: report.expiresAt,
                    toDropbox,
                });
                return setState({ step: 'sent', share: report });
            case 'dropbox-found':
                return setDropboxTitle(report.title);
            case 'cancelled':
                return setState({ step: 'choosing' });
            case 'failed':
                return setState({ step: 'choosing', error: report.message });
        }
    });

    useEffect(() => {
        if (dropbox !== undefined) {
            run({ type: 'find-dropbox', id: dropbox, fragment });
        }
    }, [run, dropbox, fragment]);

    const size = files.reduce((total, { file }) => total + file.size, 0);
    const tooLarge = size > maxSize;

    const submit = () => {
        setState({ step: 'sending', done: 0, total: 0 });
        run({
            type: 'send',
            options: {
                files,
                expiresIn,
                maxDownloads: toDropbox ? null : maxDownloads,
                passphrase: toDropbox ? null : passphrase || null,
                uploadToken: pass ?? (uploadToken.trim() || null),
                dropbox: toDropbox ? { id: dropbox, fragment } : null,
                title: toDropbox ? null : title.trim() || null,
                email: toDropbox ? null : email.trim() || null,
            },
        });
    };

    const startOver = () => {
        setFiles([]);
        setPassphrase('');
        setTitle('');
        setState({ step: 'choosing' });
    };

    if (state.step === 'sent') {
        if (toDropbox) {
            return <SentToDropbox share={state.share} onStartOver={startOver} />;
        }
        return (
            <SentShare
                share={state.share}
                hasPassphrase={passphrase !== ''}
                email={email.trim()}
                onStartOver={startOver}
            />
        );
    }

    if (state.step === 'sending') {
        return (
            <Layout
                title={t('send.sending.title', { count: files.length, n: formatNumber(files.length) })}
                intro={t('send.sending.intro')}
            >
                <Head title={t('send.sending.headTitle')} />
                <Progress
                    label={state.total === 0 ? t('common.preparing') : t('send.sending.progress')}
                    done={state.done}
                    total={state.total}
                />
                <Button onClick={() => run({ type: 'cancel' })}>{t('common.cancel')}</Button>
            </Layout>
        );
    }

    return (
        <Layout
            title={
                toDropbox
                    ? dropboxTitle === null
                        ? t('send.dropboxTitle')
                        : t('send.dropboxTitleNamed', { title: dropboxTitle })
                    : t('send.title')
            }
            intro={toDropbox ? t('send.dropboxIntro') : t('send.intro')}
        >
            <Head title={toDropbox ? t('send.dropboxHeadTitle') : ''} />
            {blocked ? (
                <SignInPrompt action="send" />
            ) : (
                <form
                    className="space-y-6"
                    onSubmit={(event) => {
                        event.preventDefault();
                        submit();
                    }}
                >
                    {files.length > 0 && (
                        <FileTree
                            files={files.map(({ path, file }) => ({ path, size: file.size }))}
                            onRemove={(paths) => {
                                const removed = new Set(paths);
                                setFiles(files.filter((source) => !removed.has(source.path)));
                            }}
                        />
                    )}
                    <DropZone
                        compact={files.length > 0}
                        maxSize={maxSize}
                        onAdd={(added) => setFiles((current) => mergeFiles(current, added))}
                    />

                    {files.length > 0 && (
                        <>
                            {!toDropbox && (
                                <Input
                                    label={t('send.titleField')}
                                    badge={t('send.titleBadge')}
                                    descriptionTrailing={t('send.titleDescription')}
                                    placeholder={t('send.titlePlaceholder')}
                                    value={title}
                                    maxLength={100}
                                    autoComplete="off"
                                    onValueChange={setTitle}
                                />
                            )}
                            {!toDropbox && (
                                <div className="grid gap-6 sm:grid-cols-[1fr_1fr_2fr]">
                                    <Select
                                        label={t('common.expiresAfter')}
                                        value={String(expiresIn)}
                                        onValueChange={(value) => setExpiresIn(Number(value))}
                                    >
                                        {lifetimes(maxExpiry).map(({ seconds, label }) => (
                                            <Select.Option key={seconds} value={seconds}>
                                                {label}
                                            </Select.Option>
                                        ))}
                                    </Select>
                                    <Select
                                        label={t('send.downloadLimit')}
                                        value={String(maxDownloads ?? '')}
                                        onValueChange={(value) => setMaxDownloads(Number(value) || null)}
                                    >
                                        <Select.Option value="">{t('send.noLimit')}</Select.Option>
                                        {DOWNLOAD_LIMITS.map((limit) => (
                                            <Select.Option key={limit} value={limit}>
                                                {t('send.downloads', { count: limit })}
                                            </Select.Option>
                                        ))}
                                    </Select>
                                    <Input
                                        label={t('common.passphrase')}
                                        badge={t('common.optional')}
                                        value={passphrase}
                                        autoComplete="off"
                                        autoCapitalize="none"
                                        spellCheck={false}
                                        copyable={passphrase !== ''}
                                        iconTrailing={
                                            <Tooltip content={t('send.generatePassphrase')}>
                                                <Button
                                                    size="sm"
                                                    variant="subtle"
                                                    icon={SparklesIcon}
                                                    className="-mr-1"
                                                    aria-label={t('send.generatePassphrase')}
                                                    onClick={() => setPassphrase(generatePassphrase())}
                                                />
                                            </Tooltip>
                                        }
                                        onValueChange={setPassphrase}
                                    />
                                </div>
                            )}
                            {!toDropbox && sending?.mayNotify && (
                                <Input
                                    label={t('send.emailField')}
                                    badge={t('common.optional')}
                                    descriptionTrailing={
                                        user ? t('send.emailDescriptionAccount') : t('send.emailDescription')
                                    }
                                    type="email"
                                    placeholder={user?.email}
                                    value={email}
                                    autoComplete="email"
                                    onValueChange={setEmail}
                                />
                            )}
                            {needsUploadToken && (
                                <Input
                                    label={t('common.uploadToken')}
                                    descriptionTrailing={
                                        accounts
                                            ? t('send.uploadTokenDescriptionWithAccounts')
                                            : t('send.uploadTokenDescription')
                                    }
                                    type="password"
                                    required
                                    value={uploadToken}
                                    autoComplete="current-password"
                                    onValueChange={setUploadToken}
                                />
                            )}
                            {tooLarge && (
                                <ErrorMessage>
                                    {t('send.tooLarge', { size: formatSize(size), max: formatSize(maxSize) })}
                                </ErrorMessage>
                            )}
                            {tooLarge && accountLimits && size <= accountLimits.maxSize && (
                                <SignInForMore
                                    limits={{ maxSize, maxExpiry }}
                                    accountLimits={accountLimits}
                                    only="size"
                                />
                            )}
                            {state.error && <ErrorMessage>{state.error}</ErrorMessage>}
                            <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:gap-4">
                                <Button
                                    type="submit"
                                    variant="primary"
                                    icon={LockClosedIcon}
                                    disabled={tooLarge}
                                    className="w-full sm:w-auto"
                                >
                                    {t('send.submit', {
                                        count: files.length,
                                        n: formatNumber(files.length),
                                        size: formatSize(size),
                                    })}
                                </Button>
                                <Text size="sm">
                                    <Trans
                                        i18nKey="send.acceptTerms"
                                        components={{ to: <Link href={localize('/terms')} /> }}
                                    />
                                </Text>
                            </div>
                        </>
                    )}
                </form>
            )}
            {files.length === 0 && !toDropbox && (
                <>
                    <Text className="text-center">
                        <Trans i18nKey="send.wantFiles" components={{ to: <Link href={localize('/dropbox')} /> }} />
                    </Text>
                    {accountLimits && <SignInForMore limits={{ maxSize, maxExpiry }} accountLimits={accountLimits} />}
                    <Features maxSize={maxSize} maxExpiry={maxExpiry} />
                </>
            )}
        </Layout>
    );
}

function SentShare({
    share,
    hasPassphrase,
    email,
    onStartOver,
}: {
    share: Sent;
    hasPassphrase: boolean;
    /** Where the sender asked to hear of downloads, or empty. */
    email: string;
    onStartOver: () => void;
}) {
    const { t } = useTranslation();
    const { user } = useShared();
    const address = `${window.location.origin}/s/${share.id}`;

    return (
        <Layout
            title={t('sent.title')}
            intro={t(hasPassphrase ? 'sent.introWithPassphrase' : 'sent.intro', {
                date: formatDate(share.expiresAt),
            })}
        >
            <Head title={t('sent.title')} />
            <Card>
                <p data-testid="share-link" className="font-mono text-sm wrap-anywhere select-all">
                    {address}
                    <span className="rounded bg-accent/10 text-accent-content">#{share.fragment}</span>
                </p>
                <Text className="mt-3">{t('sent.keyExplanation')}</Text>
                <div className="mt-5 flex flex-wrap gap-3">
                    <CopyButton variant="primary" label={t('sent.copyLink')} text={`${address}#${share.fragment}`} />
                    <Button onClick={onStartOver}>{t('common.sendMoreFiles')}</Button>
                </div>
            </Card>
            {email !== '' && (
                <Callout icon={BellIcon} variant={share.emailPending ? 'warning' : 'secondary'}>
                    {t(share.emailPending ? 'sent.confirmEmail' : 'sent.willEmail', { email })}
                </Callout>
            )}
            <div className="flex flex-wrap items-center justify-between gap-3">
                <div>
                    <Text>{t('sent.deleteEarly')}</Text>
                    {user && (
                        <Text className="mt-1">
                            <Trans i18nKey="sent.inHistory" components={{ to: <Link href={localize('/history')} /> }} />
                        </Text>
                    )}
                </div>
                <CopyButton label={t('common.copyDeleteLink')} text={`${address}#delete.${share.ownerToken}`} />
            </div>
        </Layout>
    );
}

function SentToDropbox({ share, onStartOver }: { share: Sent; onStartOver: () => void }) {
    const { t } = useTranslation();
    const deleteLink = `${window.location.origin}/s/${share.id}#delete.${share.ownerToken}`;

    return (
        <Layout
            title={t('sent.dropbox.title')}
            intro={t(share.notifies ? 'sent.dropbox.introNotified' : 'sent.dropbox.intro')}
        >
            <Head title={t('sent.dropbox.headTitle')} />
            <div className="flex flex-wrap gap-3">
                <Button variant="primary" onClick={onStartOver}>
                    {t('common.sendMoreFiles')}
                </Button>
            </div>
            <div className="flex flex-wrap items-center justify-between gap-3">
                <Text>{t('sent.dropbox.takeBack')}</Text>
                <CopyButton label={t('common.copyDeleteLink')} text={deleteLink} />
            </div>
        </Layout>
    );
}
