import { Button, Input, Link, Text } from '@fluxui-dev/react';
import { ArrowDownTrayIcon, TrashIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { ErrorMessage } from '../components/ErrorMessage';
import { FileList } from '../components/FileList';
import { Layout } from '../components/Layout';
import { Progress } from '../components/Progress';
import { formatDate, formatNumber, formatSize } from '../format';
import { i18next, localize } from '../i18n';
import { forget } from '../history';
import { useFragment, useLeaveWarning, useTransfer } from '../hooks';
import { deleteShare } from '../transfer/api';
import type { Manifest } from '../transfer/messages';

const DELETE_PREFIX = 'delete.';

export default function Receive({ id }: { id: string }) {
    const { t } = useTranslation();
    const fragment = useFragment();

    if (fragment === '') {
        return (
            <Layout title={t('common.linkIncomplete')} intro={t('receive.incompleteIntro')}>
                <Head title={t('common.incompleteLink')} />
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
    /** The sender's title, which isn't encrypted. */
    title: string | null;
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
    const { t } = useTranslation();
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
            <Layout title={t('receive.unavailableTitle')} intro={state.error}>
                <Head title={t('common.cantBeOpened')} />
            </Layout>
        );
    }

    if (!details) {
        return (
            <Layout
                title={needsPassphrase ? t('receive.needsPassphrase') : t('receive.opening')}
                intro={needsPassphrase ? t('receive.askSender') : undefined}
            >
                <Head title={t('receive.headTitle')} />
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
                            {t('receive.openFiles')}
                        </Button>
                    </form>
                )}
            </Layout>
        );
    }

    const { files } = details.manifest;
    const size = files.reduce((total, file) => total + file.size, 0);

    return (
        <Layout
            title={details.title ?? t('receive.title', { count: files.length, n: formatNumber(files.length) })}
            intro={describeLimits(details)}
        >
            <Head title={t('receive.headTitle')} />
            <FileList files={files} />
            {state.step === 'downloading' && (
                <>
                    <Progress
                        label={state.total === 0 ? t('common.preparing') : t('common.downloadingAndDecrypting')}
                        done={state.done}
                        total={state.total}
                    />
                    <Button onClick={() => run({ type: 'cancel' })}>{t('common.cancel')}</Button>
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
                        {t(files.length > 1 ? 'receive.downloadZip' : 'receive.downloadOne', {
                            size: formatSize(size),
                        })}
                    </Button>
                </>
            )}
            <Text size="sm">
                <Link href={`${localize('/abuse')}#${encodeURIComponent(location.href)}`} variant="subtle">
                    {t('receive.report')}
                </Link>
            </Text>
            {state.step === 'downloaded' && (
                <div className="flex flex-wrap items-center justify-between gap-3">
                    <Text role="status" variant="strong" className="wrap-anywhere">
                        {t('common.savedAs', { name: state.name })}
                    </Text>
                    {state.url && <SaveAgain url={state.url} name={state.name} />}
                </div>
            )}
        </Layout>
    );
}

function describeLimits({ expiresAt, downloadsLeft }: Details): string {
    const date = formatDate(expiresAt);
    if (downloadsLeft === null) {
        return i18next.t('receive.limits.until', { date });
    }

    if (downloadsLeft === 0) {
        return i18next.t('receive.limits.lastDownload');
    }

    return i18next.t('receive.limits.more', { date, count: downloadsLeft });
}

function SaveAgain({ url, name }: { url: string; name: string }) {
    const { t } = useTranslation();

    return <Button onClick={() => save(url, name)}>{t('receive.saveAgain')}</Button>;
}

function save(url: string, name: string): void {
    const link = document.createElement('a');
    link.href = url;
    link.download = name;
    link.click();
}

function DeleteShare({ id, ownerToken }: { id: string; ownerToken: string }) {
    const { t } = useTranslation();
    const [state, setState] = useState<'asking' | 'deleting' | 'deleted' | { error: string }>('asking');

    if (state === 'deleted') {
        return (
            <Layout title={t('receive.delete.doneTitle')} intro={t('receive.delete.doneIntro')}>
                <Head title={t('common.deleted')} />
            </Layout>
        );
    }

    return (
        <Layout title={t('receive.delete.title')} intro={t('receive.delete.intro')}>
            <Head title={t('receive.delete.headTitle')} />
            {typeof state === 'object' && <ErrorMessage>{state.error}</ErrorMessage>}
            <Button
                variant="danger"
                icon={TrashIcon}
                loading={state === 'deleting'}
                onClick={() => {
                    setState('deleting');
                    deleteShare(id, ownerToken).then(
                        () => {
                            forget(id);
                            setState('deleted');
                        },
                        (error: Error) => setState({ error: error.message }),
                    );
                }}
            >
                {t('receive.delete.button')}
            </Button>
        </Layout>
    );
}
