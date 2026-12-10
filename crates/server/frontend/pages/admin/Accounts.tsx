import {
    Avatar,
    Button,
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
import { MagnifyingGlassIcon } from '@fluxui-dev/react/icons';
import { Form, Head } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { AccountBadges, type AdminAccount, signInMethod } from '../../components/AdminAccount';
import { AdminLayout } from '../../components/AdminLayout';
import { Pagination, type Paginator } from '../../components/Pagination';
import { formatDate } from '../../lib/format';
import { localize } from '../../i18n';

interface Props {
    accounts: Paginator & { data: AdminAccount[] };
    search: string | null;
}

export default function Accounts({ accounts, search }: Props) {
    const { t } = useTranslation();

    return (
        <AdminLayout title={t('admin.accounts')}>
            <Head title={t('admin.accounts')} />

            <Form action="/admin/accounts" method="get" className="flex flex-wrap items-end gap-3">
                <Input
                    name="search"
                    type="search"
                    aria-label={t('admin.list.search')}
                    placeholder={t('admin.list.search')}
                    defaultValue={search ?? ''}
                    icon={MagnifyingGlassIcon}
                    className="flex-1"
                />
                <Button type="submit">{t('admin.list.searchButton')}</Button>
                {search && (
                    <Button href={localize('/admin/accounts')} variant="ghost">
                        {t('admin.list.clear')}
                    </Button>
                )}
            </Form>

            {accounts.data.length === 0 ? (
                <Text>{t('admin.list.empty')}</Text>
            ) : (
                <div>
                    <Table>
                        <TableColumns>
                            <TableColumn>{t('admin.list.account')}</TableColumn>
                            <TableColumn className="max-sm:hidden">{t('admin.list.signIn')}</TableColumn>
                            <TableColumn className="max-sm:hidden">{t('admin.list.created')}</TableColumn>
                        </TableColumns>
                        <TableRows>
                            {accounts.data.map((account) => (
                                <TableRow key={account.id}>
                                    <TableCell>
                                        <div className="flex items-center gap-3">
                                            <Avatar
                                                size="sm"
                                                src={account.avatar}
                                                name={account.name ?? account.email}
                                            />
                                            <div className="min-w-0">
                                                <Link
                                                    href={localize(`/admin/accounts/${account.id}`)}
                                                    variant="ghost"
                                                    className="font-medium wrap-anywhere"
                                                >
                                                    {account.email}
                                                </Link>
                                                <div className="flex flex-wrap items-center gap-2">
                                                    {account.name && <Text size="sm">{account.name}</Text>}
                                                    <AccountBadges account={account} />
                                                </div>
                                            </div>
                                        </div>
                                    </TableCell>
                                    <TableCell className="max-sm:hidden">{signInMethod(account, t)}</TableCell>
                                    <TableCell className="whitespace-nowrap max-sm:hidden">
                                        {formatDate(account.createdAt)}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableRows>
                    </Table>
                    <Pagination paginator={accounts} />
                </div>
            )}
        </AdminLayout>
    );
}
