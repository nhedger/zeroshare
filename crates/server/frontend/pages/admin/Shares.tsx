import {
    Badge,
    Button,
    Checkbox,
    Dropdown,
    Input,
    Link,
    Table,
    TableCell,
    TableColumn,
    TableColumns,
    TableRow,
    TableRows,
    Text,
} from '@fluxui-dev/react';
import {
    ArrowDownTrayIcon,
    EllipsisHorizontalIcon,
    LockClosedIcon,
    LockOpenIcon,
    MagnifyingGlassIcon,
    TrashIcon,
} from '@fluxui-dev/react/icons';
import { Form, Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AdminLayout } from '../../components/AdminLayout';
import { FilterChip } from '../../components/FilterChip';
import { Pagination, type Paginator } from '../../components/Pagination';
import { formatDate, formatDay, formatNumber, formatSize } from '../../lib/format';
import { localize } from '../../i18n';
import { confirmAction } from '../../lib/confirm';

type Status = 'uploading' | 'available' | 'held' | 'expired' | 'usedUp';

interface Share {
    id: string | null;
    title: string | null;
    status: Status;
    size: number;
    downloads: number;
    maxDownloads: number | null;
    toDropbox: boolean;
    sender: { id: number; email: string } | null;
    senderIp: string | null;
    createdAt: string;
    expiresAt: string;
}

interface Props {
    shares: Paginator & { data: Share[] };
    search: string | null;
    /** Only shares uploaded from this address. */
    ip: string | null;
    /** Only held shares. */
    held: boolean;
}

const STATUS_COLORS: Partial<Record<Status, 'green' | 'amber' | 'blue'>> = {
    available: 'green',
    held: 'amber',
    uploading: 'blue',
};

export default function Shares({ shares, search, ip, held }: Props) {
    const { t } = useTranslation();
    const [selected, setSelected] = useState<string[]>([]);
    // A new page of shares starts with nothing selected.
    const [shown, setShown] = useState(shares.data);
    if (shown !== shares.data) {
        setShown(shares.data);
        setSelected([]);
    }

    return (
        <AdminLayout title={t('admin.shares.title')}>
            <Head title={t('admin.shares.title')} />

            <Text size="sm">{t('admin.shares.private')}</Text>

            <Form action="/admin/shares" method="get" className="flex flex-wrap items-end gap-3">
                <Input
                    name="search"
                    type="search"
                    aria-label={t('admin.shares.search')}
                    placeholder={t('admin.shares.search')}
                    defaultValue={search ?? ''}
                    icon={MagnifyingGlassIcon}
                    className="min-w-60 flex-1"
                />
                {ip && <input type="hidden" name="ip" value={ip} />}
                {held && <input type="hidden" name="held" value="true" />}
                <Button type="submit">{t('admin.list.searchButton')}</Button>
                {(search || ip || held) && (
                    <Button href={localize('/admin/shares')} variant="ghost">
                        {t('admin.list.clear')}
                    </Button>
                )}
            </Form>

            {(ip || held) && (
                <div className="flex flex-wrap gap-4">
                    {ip && (
                        <FilterChip
                            label={t('admin.shares.fromIp')}
                            value={ip}
                            clearLabel={t('admin.shares.clearIp')}
                            clearHref={sharesUrl({ search, held })}
                            mono
                        />
                    )}
                    {held && (
                        <FilterChip
                            label={t('admin.shares.onlyHeld')}
                            clearLabel={t('admin.shares.clearHeld')}
                            clearHref={sharesUrl({ search, ip })}
                        />
                    )}
                </div>
            )}

            {shares.data.length === 0 ? (
                <Text>{search ? t('admin.shares.noMatch') : t('admin.shares.empty')}</Text>
            ) : (
                <Checkbox.Group value={selected} onValueChange={setSelected}>
                    <BatchActions
                        selected={selected}
                        shares={shares.data}
                        onDone={() => setSelected([])}
                        onClear={() => setSelected([])}
                    />
                    <Table>
                        <TableColumns>
                            <TableColumn className="w-0">
                                <Checkbox.All aria-label={t('admin.shares.selectAll')} />
                            </TableColumn>
                            <TableColumn>{t('admin.shares.share')}</TableColumn>
                            <TableColumn>{t('admin.shares.sender')}</TableColumn>
                            <TableColumn className="max-sm:hidden">{t('admin.shares.sent')}</TableColumn>
                            <TableColumn align="end" className="max-sm:hidden">
                                <span title={t('admin.account.downloads')} className="inline-flex">
                                    <ArrowDownTrayIcon variant="micro" aria-hidden className="size-4" />
                                    <span className="sr-only">{t('admin.account.downloads')}</span>
                                </span>
                            </TableColumn>
                            <TableColumn>
                                <span className="sr-only">{t('admin.shares.actions')}</span>
                            </TableColumn>
                        </TableColumns>
                        <TableRows>
                            {shares.data.map((share, index) => (
                                <TableRow key={share.id ?? index}>
                                    <TableCell className="align-top">
                                        {share.id && (
                                            <Checkbox
                                                value={share.id}
                                                aria-label={t('admin.shares.select', {
                                                    share: share.title ?? share.id,
                                                })}
                                            />
                                        )}
                                    </TableCell>
                                    <TableCell className="align-top whitespace-normal max-sm:max-w-32">
                                        <div className="flex flex-wrap items-center gap-x-2 gap-y-1">
                                            <Title title={share.title} id={share.id} />
                                            <Badge size="sm" color={STATUS_COLORS[share.status]}>
                                                {t(`admin.shares.status.${share.status}`)}
                                            </Badge>
                                        </div>
                                        <Text size="sm" className="mt-1 tabular-nums">
                                            {formatSize(share.size)}
                                        </Text>
                                    </TableCell>
                                    <TableCell className="align-top whitespace-normal">
                                        <Sender share={share} />
                                        {share.senderIp && (
                                            <Link
                                                href={sharesUrl({ ip: share.senderIp })}
                                                variant="subtle"
                                                title={t('admin.shares.filterIp')}
                                                className="mt-1 block font-mono text-xs wrap-anywhere"
                                            >
                                                {share.senderIp}
                                            </Link>
                                        )}
                                    </TableCell>
                                    <TableCell className="align-top whitespace-nowrap max-sm:hidden">
                                        <span title={formatDate(share.createdAt)}>{formatDay(share.createdAt)}</span>
                                        <Text size="sm" className="mt-1">
                                            {t('admin.shares.expiresOn', { date: formatDay(share.expiresAt) })}
                                        </Text>
                                    </TableCell>
                                    <TableCell
                                        align="end"
                                        className="align-top whitespace-nowrap tabular-nums max-sm:hidden"
                                    >
                                        {formatNumber(share.downloads)}
                                        {share.maxDownloads !== null && (
                                            <span className="text-zinc-500 dark:text-zinc-400">
                                                {' '}
                                                / {formatNumber(share.maxDownloads)}
                                            </span>
                                        )}
                                    </TableCell>
                                    <TableCell align="end" className="align-top">
                                        {share.id && <Actions share={share} id={share.id} />}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableRows>
                    </Table>
                    <Pagination paginator={shares} />
                </Checkbox.Group>
            )}
        </AdminLayout>
    );
}

/** The account that sent the share, or where it came from without one. */
function Sender({ share }: { share: Share }) {
    const { t } = useTranslation();

    if (share.sender) {
        return (
            <Link
                href={localize(`/admin/accounts/${share.sender.id}`)}
                variant="ghost"
                title={share.sender.email}
                className="block max-w-32 truncate sm:max-w-52"
            >
                {share.sender.email}
            </Link>
        );
    }

    return (
        <span className="text-zinc-500 dark:text-zinc-400">
            {share.toDropbox ? t('admin.account.toDropbox') : t('admin.shares.guest')}
        </span>
    );
}

/** The shares page with only these filters. */
function sharesUrl({ search, ip, held }: { search?: string | null; ip?: string | null; held?: boolean }): string {
    const query = new URLSearchParams();
    if (search) {
        query.set('search', search);
    }
    if (ip) {
        query.set('ip', ip);
    }
    if (held) {
        query.set('held', 'true');
    }
    const rest = query.toString();

    return localize(`/admin/shares${rest ? `?${rest}` : ''}`);
}

/** Visit options that come back to this page, filters and all, once an action is done. */
function stayHere(onSuccess?: () => void) {
    const here = location.pathname + location.search;

    // Pages send no referrer, so the server redirects back to the first page: return to this one.
    return {
        preserveScroll: true,
        onSuccess: () => {
            onSuccess?.();
            if (location.pathname + location.search !== here) {
                router.visit(here, { preserveScroll: true, replace: true });
            }
        },
    };
}

/** What can be done to every selected share at once. */
function BatchActions({
    selected,
    shares,
    onDone,
    onClear,
}: {
    selected: string[];
    shares: Share[];
    onDone: () => void;
    onClear: () => void;
}) {
    const { t } = useTranslation();
    if (selected.length === 0) {
        return null;
    }
    const chosen = shares.filter((share) => share.id && selected.includes(share.id));
    const n = formatNumber(selected.length);
    const run = (action: 'hold' | 'release' | 'delete') =>
        router.post('/admin/shares/batch', { action, ids: selected }, stayHere(onDone));

    return (
        <div className="mb-3 flex flex-wrap items-center gap-2">
            <Text size="sm" variant="strong" className="me-auto tabular-nums">
                {t('admin.shares.selected', { count: selected.length, n })}
            </Text>
            {chosen.some((share) => share.status !== 'held') && (
                <Button size="sm" icon={LockClosedIcon} onClick={() => run('hold')}>
                    {t('admin.reports.hold')}
                </Button>
            )}
            {chosen.some((share) => share.status === 'held') && (
                <Button
                    size="sm"
                    icon={LockOpenIcon}
                    onClick={async () => {
                        if (
                            await confirmAction({
                                message: t('admin.shares.confirmRelease', { count: selected.length, n }),
                                action: t('admin.reports.release'),
                            })
                        ) {
                            run('release');
                        }
                    }}
                >
                    {t('admin.reports.release')}
                </Button>
            )}
            <Button
                size="sm"
                variant="danger"
                icon={TrashIcon}
                onClick={async () => {
                    if (
                        await confirmAction({
                            message: t('admin.shares.confirmDelete', { count: selected.length, n }),
                            action: t('common.delete'),
                            danger: true,
                        })
                    ) {
                        run('delete');
                    }
                }}
            >
                {t('common.delete')}
            </Button>
            <Button size="sm" variant="ghost" onClick={onClear}>
                {t('admin.shares.clearSelection')}
            </Button>
        </div>
    );
}

function Actions({ share, id }: { share: Share; id: string }) {
    const { t } = useTranslation();
    const options = stayHere();

    return (
        <Dropdown align="end">
            <Dropdown.Trigger>
                <Button
                    size="sm"
                    variant="ghost"
                    icon={EllipsisHorizontalIcon}
                    aria-label={t('admin.shares.actions')}
                />
            </Dropdown.Trigger>
            <Dropdown.Menu>
                {share.status === 'held' ? (
                    <Dropdown.Item
                        icon={LockOpenIcon}
                        onClick={async () => {
                            if (
                                await confirmAction({
                                    message: t('admin.reports.confirmRelease'),
                                    action: t('admin.reports.release'),
                                })
                            ) {
                                router.delete(`/admin/shares/${id}/hold`, options);
                            }
                        }}
                    >
                        {t('admin.reports.release')}
                    </Dropdown.Item>
                ) : (
                    <Dropdown.Item
                        icon={LockClosedIcon}
                        onClick={() => router.post(`/admin/shares/${id}/hold`, {}, options)}
                    >
                        {t('admin.reports.hold')}
                    </Dropdown.Item>
                )}
                <Dropdown.Item
                    variant="danger"
                    icon={TrashIcon}
                    onClick={async () => {
                        if (
                            await confirmAction({
                                message: t('admin.reports.confirmDelete'),
                                action: t('admin.reports.deleteShare'),
                                danger: true,
                            })
                        ) {
                            router.delete(`/admin/shares/${id}`, options);
                        }
                    }}
                >
                    {t('admin.reports.deleteShare')}
                </Dropdown.Item>
            </Dropdown.Menu>
        </Dropdown>
    );
}

/** The share's title, which isn't encrypted, or else its ID. */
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
