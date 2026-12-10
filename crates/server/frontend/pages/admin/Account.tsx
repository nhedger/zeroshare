import {
    Avatar,
    Button,
    Callout,
    Heading,
    Link,
    Table,
    TableCell,
    TableColumn,
    TableColumns,
    TableRow,
    TableRows,
    Text,
} from '@fluxui-dev/react';
import { ArrowLeftIcon, ArrowUturnLeftIcon, NoSymbolIcon, TrashIcon } from '@fluxui-dev/react/icons';
import { Head, router } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { AccountBadges, type AdminAccount, signInMethod } from '../../components/AdminAccount';
import { AdminLayout } from '../../components/AdminLayout';
import { formatDate, formatNumber, formatSize } from '../../lib/format';
import { localize } from '../../i18n';
import { confirmAction } from '../../lib/confirm';

interface Props {
    account: AdminAccount;
    shares: {
        id: string | null;
        title: string | null;
        size: number;
        downloads: number;
        maxDownloads: number | null;
        toDropbox: boolean;
        createdAt: string;
        expiresAt: string;
    }[];
    dropboxes: {
        id: string;
        title: string | null;
        uploads: number;
        size: number;
        notifies: boolean;
        createdAt: string;
        expiresAt: string;
    }[];
    tokens: { name: string; createdAt: string; lastUsedAt: string | null }[];
}

export default function Account({ account, shares, dropboxes, tokens }: Props) {
    const { t } = useTranslation();
    const url = `/admin/accounts/${account.id}`;

    return (
        <AdminLayout>
            <Head title={account.email} />

            <div className="space-y-4">
                <Link
                    href={localize('/admin/accounts')}
                    variant="subtle"
                    className="inline-flex items-center gap-1 text-sm"
                >
                    <ArrowLeftIcon className="size-4" />
                    {t('admin.account.back')}
                </Link>
                <div className="flex flex-wrap items-center gap-3">
                    <Avatar src={account.avatar} name={account.name ?? account.email} />
                    <div className="min-w-0">
                        <Heading level={1} size="lg" className="wrap-anywhere">
                            {account.name ?? account.email}
                        </Heading>
                        {account.name && <Text className="wrap-anywhere">{account.email}</Text>}
                        <Text className="mt-1">
                            {t('admin.account.details', {
                                provider: signInMethod(account, t),
                                created: formatDate(account.createdAt),
                            })}
                        </Text>
                        <div className="mt-1 flex flex-wrap gap-2">
                            <AccountBadges account={account} />
                        </div>
                    </div>
                </div>

                {account.suspendedAt && (
                    <Callout variant="danger">
                        {t('admin.account.suspendedSince', { date: formatDate(account.suspendedAt) })}
                    </Callout>
                )}

                {account.isAdmin ? (
                    <Text size="sm">{t('admin.account.adminNote')}</Text>
                ) : (
                    <div className="flex flex-wrap gap-3">
                        {account.suspendedAt ? (
                            <Button
                                icon={ArrowUturnLeftIcon}
                                onClick={() => router.delete(`${url}/suspension`, { preserveScroll: true })}
                            >
                                {t('admin.account.restore')}
                            </Button>
                        ) : (
                            <Button
                                icon={NoSymbolIcon}
                                onClick={async () => {
                                    if (
                                        await confirmAction({
                                            message: t('admin.account.confirmSuspend', { email: account.email }),
                                            action: t('admin.account.suspend'),
                                            danger: true,
                                        })
                                    ) {
                                        router.post(`${url}/suspension`, {}, { preserveScroll: true });
                                    }
                                }}
                            >
                                {t('admin.account.suspend')}
                            </Button>
                        )}
                        {!account.suspendedAt && (
                            <Button
                                icon={NoSymbolIcon}
                                onClick={async () => {
                                    if (
                                        await confirmAction({
                                            message: t('admin.account.confirmSuspendQuietly', { email: account.email }),
                                            action: t('admin.account.suspendQuietly'),
                                            danger: true,
                                        })
                                    ) {
                                        router.post(`${url}/suspension`, { notify: false }, { preserveScroll: true });
                                    }
                                }}
                            >
                                {t('admin.account.suspendQuietly')}
                            </Button>
                        )}
                        <Button
                            variant="danger"
                            icon={TrashIcon}
                            onClick={async () => {
                                if (
                                    await confirmAction({
                                        message: t('admin.account.confirmDelete', { email: account.email }),
                                        action: t('admin.account.delete'),
                                        danger: true,
                                    })
                                ) {
                                    router.delete(url);
                                }
                            }}
                        >
                            {t('admin.account.delete')}
                        </Button>
                    </div>
                )}
            </div>

            <Section title={t('admin.account.shares')} empty={shares.length === 0}>
                <Table>
                    <TableColumns>
                        <TableColumn>{t('send.titleField')}</TableColumn>
                        <TableColumn align="end">{t('admin.account.size')}</TableColumn>
                        <TableColumn align="end">{t('admin.account.downloads')}</TableColumn>
                        <TableColumn>{t('admin.account.expires')}</TableColumn>
                    </TableColumns>
                    <TableRows>
                        {shares.map((share) => (
                            <TableRow key={share.id}>
                                <TableCell>
                                    <Title title={share.title} id={share.id} />
                                    {share.toDropbox && <Text size="sm">{t('admin.account.toDropbox')}</Text>}
                                </TableCell>
                                <TableCell align="end" className="whitespace-nowrap tabular-nums">
                                    {formatSize(share.size)}
                                </TableCell>
                                <TableCell align="end" className="tabular-nums">
                                    {formatNumber(share.downloads)}
                                    {share.maxDownloads !== null && ` / ${formatNumber(share.maxDownloads)}`}
                                </TableCell>
                                <TableCell className="whitespace-nowrap">{formatDate(share.expiresAt)}</TableCell>
                            </TableRow>
                        ))}
                    </TableRows>
                </Table>
            </Section>

            <Section title={t('admin.account.dropboxes')} empty={dropboxes.length === 0}>
                <Table>
                    <TableColumns>
                        <TableColumn>{t('send.titleField')}</TableColumn>
                        <TableColumn align="end">{t('admin.account.uploads')}</TableColumn>
                        <TableColumn align="end">{t('admin.account.size')}</TableColumn>
                        <TableColumn>{t('admin.account.expires')}</TableColumn>
                    </TableColumns>
                    <TableRows>
                        {dropboxes.map((dropbox) => (
                            <TableRow key={dropbox.id}>
                                <TableCell>
                                    <Title title={dropbox.title} id={dropbox.id} />
                                    {dropbox.notifies && <Text size="sm">{t('admin.account.notifies')}</Text>}
                                </TableCell>
                                <TableCell align="end" className="tabular-nums">
                                    {formatNumber(dropbox.uploads)}
                                </TableCell>
                                <TableCell align="end" className="whitespace-nowrap tabular-nums">
                                    {formatSize(dropbox.size)}
                                </TableCell>
                                <TableCell className="whitespace-nowrap">{formatDate(dropbox.expiresAt)}</TableCell>
                            </TableRow>
                        ))}
                    </TableRows>
                </Table>
            </Section>

            <Section title={t('admin.account.tokens')} empty={tokens.length === 0}>
                <Table>
                    <TableColumns>
                        <TableColumn>{t('account.tokens.name')}</TableColumn>
                        <TableColumn>{t('admin.list.created')}</TableColumn>
                        <TableColumn>{t('admin.account.lastUsed')}</TableColumn>
                    </TableColumns>
                    <TableRows>
                        {tokens.map((token, index) => (
                            <TableRow key={index}>
                                <TableCell className="wrap-anywhere">{token.name}</TableCell>
                                <TableCell className="whitespace-nowrap">{formatDate(token.createdAt)}</TableCell>
                                <TableCell className="whitespace-nowrap">
                                    {token.lastUsedAt ? formatDate(token.lastUsedAt) : t('admin.account.never')}
                                </TableCell>
                            </TableRow>
                        ))}
                    </TableRows>
                </Table>
            </Section>
        </AdminLayout>
    );
}

function Section({ title, empty, children }: { title: string; empty: boolean; children: ReactNode }) {
    const { t } = useTranslation();

    return (
        <section className="space-y-3 pt-4">
            <Heading level={2} size="lg">
                {title}
            </Heading>
            {empty ? <Text>{t('admin.account.none')}</Text> : children}
        </section>
    );
}

/** A share's or dropbox's title, which isn't encrypted, or else its ID. */
function Title({ title, id }: { title: string | null; id: string | null }) {
    const { t } = useTranslation();

    return title ? (
        <span className="wrap-anywhere">{title}</span>
    ) : (
        <span className="text-zinc-500 dark:text-zinc-400">
            {t('admin.account.untitled')} {id && <span className="font-mono text-xs">{id}</span>}
        </span>
    );
}
