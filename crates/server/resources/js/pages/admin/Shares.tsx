import {
    Badge,
    Button,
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
    EllipsisHorizontalIcon,
    LockClosedIcon,
    LockOpenIcon,
    MagnifyingGlassIcon,
    TrashIcon,
} from '@fluxui-dev/react/icons';
import { Form, Head, router } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { AdminNav } from '../../components/AdminNav';
import { Layout } from '../../components/Layout';
import { formatDate, formatNumber, formatSize } from '../../format';
import { localize } from '../../i18n';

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
    shares: { data: Share[]; total: number; current_page: number; last_page: number };
    search: string | null;
}

const STATUS_COLORS: Partial<Record<Status, 'green' | 'amber' | 'blue'>> = {
    available: 'green',
    held: 'amber',
    uploading: 'blue',
};

export default function Shares({ shares, search }: Props) {
    const { t } = useTranslation();

    return (
        <Layout
            title={t('admin.shares.title')}
            intro={t('admin.shares.intro', { count: shares.total, n: formatNumber(shares.total) })}
        >
            <Head title={t('admin.shares.title')} />
            <AdminNav />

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
                <Button type="submit">{t('admin.list.searchButton')}</Button>
                {search && (
                    <Button href={localize('/admin/shares')} variant="ghost">
                        {t('admin.list.clear')}
                    </Button>
                )}
            </Form>

            {shares.data.length === 0 ? (
                <Text>{search ? t('admin.shares.noMatch') : t('admin.shares.empty')}</Text>
            ) : (
                <Table paginate={shares}>
                    <TableColumns>
                        <TableColumn>{t('send.titleField')}</TableColumn>
                        <TableColumn align="end">{t('admin.account.size')}</TableColumn>
                        <TableColumn align="end" className="max-sm:hidden">
                            {t('admin.account.downloads')}
                        </TableColumn>
                        <TableColumn className="max-sm:hidden">{t('admin.account.expires')}</TableColumn>
                        <TableColumn>
                            <span className="sr-only">{t('admin.shares.actions')}</span>
                        </TableColumn>
                    </TableColumns>
                    <TableRows>
                        {shares.data.map((share, index) => (
                            <TableRow key={share.id ?? index}>
                                <TableCell className="whitespace-normal">
                                    <div className="flex flex-wrap items-center gap-2">
                                        <Title title={share.title} id={share.id} />
                                        <Badge size="sm" color={STATUS_COLORS[share.status]}>
                                            {t(`admin.shares.status.${share.status}`)}
                                        </Badge>
                                    </div>
                                    <Text size="sm" className="mt-1">
                                        <Sender share={share} /> ·{' '}
                                        {t('admin.shares.sentOn', { date: formatDate(share.createdAt) })}
                                    </Text>
                                    {share.senderIp && (
                                        <Text size="sm" className="wrap-anywhere">
                                            {t('admin.shares.fromIp', { ip: share.senderIp })}
                                        </Text>
                                    )}
                                </TableCell>
                                <TableCell align="end" className="whitespace-nowrap tabular-nums">
                                    {formatSize(share.size)}
                                </TableCell>
                                <TableCell align="end" className="tabular-nums max-sm:hidden">
                                    {formatNumber(share.downloads)}
                                    {share.maxDownloads !== null && ` / ${formatNumber(share.maxDownloads)}`}
                                </TableCell>
                                <TableCell className="whitespace-normal max-sm:hidden">
                                    {formatDate(share.expiresAt)}
                                </TableCell>
                                <TableCell align="end">{share.id && <Actions share={share} id={share.id} />}</TableCell>
                            </TableRow>
                        ))}
                    </TableRows>
                </Table>
            )}
        </Layout>
    );
}

/** The account that sent the share, or where it came from without one. */
function Sender({ share }: { share: Share }) {
    const { t } = useTranslation();

    if (share.sender) {
        return (
            <Link href={localize(`/admin/accounts/${share.sender.id}`)} variant="ghost" className="wrap-anywhere">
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

function Actions({ share, id }: { share: Share; id: string }) {
    const { t } = useTranslation();
    const here = location.pathname + location.search;
    // Pages send no referrer, so the server redirects back to the first page: return to this one.
    const options = {
        preserveScroll: true,
        onSuccess: () => {
            if (location.pathname + location.search !== here) {
                router.visit(here, { preserveScroll: true, replace: true });
            }
        },
    };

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
                        onClick={() => {
                            if (confirm(t('admin.reports.confirmRelease'))) {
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
                    onClick={() => {
                        if (confirm(t('admin.reports.confirmDelete'))) {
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
