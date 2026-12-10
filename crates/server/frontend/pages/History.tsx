import { Badge, Button, Card, Heading, Text } from '@fluxui-dev/react';
import { TrashIcon, XMarkIcon } from '@fluxui-dev/react/icons';
import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { CopyButton } from '../components/CopyButton';
import { ErrorMessage } from '../components/ErrorMessage';
import { Layout } from '../components/Layout';
import { formatDate, formatNumber, formatSize } from '../lib/format';
import { currentLocale, i18next } from '../i18n';
import { forget, forgetAll, history, type Sent } from '../lib/history';
import { deleteShare } from '../lib/api';
import { confirmAction } from '../lib/confirm';

/** A share the signed-in account sent, from any device, as the server knows it: no names or link. */
interface AccountShare {
    id: string;
    title: string | null;
    size: number;
    downloads: number;
    maxDownloads: number | null;
    sentAt: string;
    expiresAt: string;
}

/** One send, from this browser's history, the account's shares, or both. */
interface Entry {
    id: string;
    size: number;
    sentAt: string;
    expiresAt: string;
    /** What this browser remembers: names, link and delete token. */
    local?: Sent;
    /** What the server knows, when the account sent it. */
    account?: AccountShare;
}

/**
 * What was sent: this browser's own sends, with their names and links, and what the account sent
 * from other devices too, which can be deleted but not opened from here.
 */
export default function History({ shares }: { shares: AccountShare[] }) {
    const { t } = useTranslation();
    const [sends, setSends] = useState(history);
    const entries = merge(sends, shares);

    return (
        <Layout title={t('history.title')} intro={t('history.introSignedIn')}>
            <Head title={t('history.title')} />
            {entries.length === 0 ? (
                <Text>{t('history.empty')}</Text>
            ) : (
                <>
                    {groups(entries).map(({ title, entries: group }) => (
                        <section key={title} className="space-y-3">
                            <Heading level={2} size="lg">
                                {title}
                            </Heading>
                            {group.map((entry) => (
                                <Row key={entry.id} entry={entry} onForget={() => setSends(forget(entry.id))} />
                            ))}
                        </section>
                    ))}
                    <Button
                        size="sm"
                        onClick={async () => {
                            const confirmed = await confirmAction({
                                message: t('history.confirmClearSignedIn'),
                                action: t('history.clear'),
                                danger: true,
                            });
                            if (!confirmed) {
                                return;
                            }
                            forgetAll();
                            setSends([]);
                            router.delete('/account/history', { preserveScroll: true });
                        }}
                    >
                        {t('history.clear')}
                    </Button>
                </>
            )}
        </Layout>
    );
}

function Row({ entry, onForget }: { entry: Entry; onForget: () => void }) {
    const { t } = useTranslation();
    const [deleting, setDeleting] = useState(false);
    const [error, setError] = useState<string | null>(null);
    const { local, account } = entry;
    const label = local?.title ?? account?.title;
    const gone = Date.parse(entry.expiresAt) <= Date.now();

    const remove = async () => {
        const confirmed = await confirmAction({
            message: `${t('receive.delete.title')} ${t('receive.delete.intro')}`,
            action: t('receive.delete.button'),
            danger: true,
        });
        if (!confirmed) {
            return;
        }
        setDeleting(true);
        setError(null);
        const failed = (message: string) => {
            setDeleting(false);
            setError(message);
        };
        if (account) {
            // The account may delete what it sent, wherever it sent it from.
            router.delete(`/account/shares/${entry.id}`, {
                preserveScroll: true,
                onSuccess: onForget,
                onError: () => failed(t('history.deleteFailed')),
            });
        } else if (local) {
            deleteShare(entry.id, ownerToken(local)).then(onForget, (error: Error) => failed(error.message));
        }
    };

    const details = t(gone ? 'history.expiredDetails' : 'history.details', {
        sent: formatDate(entry.sentAt),
        expires: formatDate(entry.expiresAt),
    });

    return (
        <Card size="sm" className={`space-y-3 ${gone ? 'opacity-70' : ''}`}>
            <div className="flex items-start justify-between gap-3">
                <div className="min-w-0">
                    {label && (
                        <Text variant="strong" className="truncate">
                            {label}
                        </Text>
                    )}
                    {local ? (
                        <Text variant={label ? undefined : 'strong'} className="flex flex-wrap items-center gap-2">
                            <span className="min-w-0 truncate">{names(local)}</span>
                            {local.toDropbox && <Badge size="sm">{t('history.toDropbox')}</Badge>}
                        </Text>
                    ) : (
                        !label && <Text variant="strong">{t('history.otherDevice')}</Text>
                    )}
                    <Text size="sm">
                        {formatSize(entry.size)} · {details}
                        {account && ` · ${downloads(account)}`}
                    </Text>
                </div>
                {local && (
                    <Button
                        size="sm"
                        variant="subtle"
                        icon={XMarkIcon}
                        aria-label={t('history.forget')}
                        title={t('history.forget')}
                        onClick={onForget}
                    />
                )}
            </div>
            {error && <ErrorMessage>{error}</ErrorMessage>}
            {!gone && (
                <div className="flex flex-wrap gap-3">
                    {local?.link && <CopyButton variant="primary" label={t('sent.copyLink')} text={local.link} />}
                    <Button icon={TrashIcon} loading={deleting} onClick={remove}>
                        {t('receive.delete.button')}
                    </Button>
                </div>
            )}
            {!local && <Text size="sm">{t('history.otherDeviceNote')}</Text>}
        </Card>
    );
}

/** The browser's sends and the account's, once each, newest first. */
function merge(sends: Sent[], shares: AccountShare[]): Entry[] {
    const accounts = new Map(shares.map((share) => [share.id, share]));
    const entries: Entry[] = sends.map((sent) => ({
        id: sent.id,
        size: sent.size,
        sentAt: sent.sentAt,
        expiresAt: sent.expiresAt,
        local: sent,
        account: accounts.get(sent.id),
    }));
    const known = new Set(sends.map((sent) => sent.id));
    for (const share of shares) {
        if (!known.has(share.id)) {
            entries.push({ ...share, account: share });
        }
    }

    return entries.sort((a, b) => Date.parse(b.sentAt) - Date.parse(a.sentAt));
}

function names(sent: Sent): string {
    const names = sent.names.join(', ');
    const more = sent.files - sent.names.length;

    return more > 0 ? i18next.t('history.andMore', { names, count: more, n: formatNumber(more) }) : names;
}

function downloads({ downloads: count, maxDownloads: max }: AccountShare): string {
    return max === null
        ? i18next.t('history.downloads', { count, n: formatNumber(count) })
        : i18next.t('history.downloadsOf', { count, n: formatNumber(count), max: formatNumber(max) });
}

/** The token that deletes the share, from the end of its delete link. */
function ownerToken(sent: Sent): string {
    return sent.deleteLink.slice(sent.deleteLink.indexOf('#delete.') + '#delete.'.length);
}

/** Sends grouped by the day they were sent, newest first, then the expired ones. */
function groups(entries: Entry[]): { title: string; entries: Entry[] }[] {
    const expired = (entry: Entry) => Date.parse(entry.expiresAt) <= Date.now();
    const days = new Map<string, Entry[]>();
    for (const entry of entries.filter((entry) => !expired(entry))) {
        const title = dayTitle(new Date(entry.sentAt));
        days.set(title, [...(days.get(title) ?? []), entry]);
    }
    const all = [...days].map(([title, group]) => ({ title, entries: group }));
    const gone = entries.filter(expired);

    return gone.length > 0 ? [...all, { title: i18next.t('history.expired'), entries: gone }] : all;
}

function dayTitle(day: Date): string {
    const today = new Date();
    const yesterday = new Date(today.getFullYear(), today.getMonth(), today.getDate() - 1);
    if (day.toDateString() === today.toDateString()) {
        return i18next.t('history.today');
    }
    if (day.toDateString() === yesterday.toDateString()) {
        return i18next.t('history.yesterday');
    }

    return new Intl.DateTimeFormat(currentLocale(), {
        weekday: 'long',
        day: 'numeric',
        month: 'long',
        year: day.getFullYear() === today.getFullYear() ? undefined : 'numeric',
    }).format(day);
}
