import { Card, Heading, Text } from '@fluxui-dev/react';
import { Head } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { AdminNav } from '../../components/AdminNav';
import { Layout } from '../../components/Layout';
import { formatNumber, formatSize } from '../../format';

interface Props {
    accounts: { total: number; verified: number; suspended: number; newThisWeek: number; tokens: number };
    storage: { liveShares: number; liveBytes: number; storedBytes: number; uploading: number; liveDropboxes: number };
    activity: {
        sharesToday: number;
        sharesThisWeek: number;
        byAccountsThisWeek: number;
        toDropboxesThisWeek: number;
        bytesThisWeek: number;
    };
}

export default function Overview({ accounts, storage, activity }: Props) {
    const { t } = useTranslation();

    return (
        <Layout title={t('admin.title')}>
            <Head title={t('admin.title')} />
            <AdminNav />

            <Group title={t('admin.stats.accountsTitle')}>
                <Stat label={t('admin.stats.total')} value={formatNumber(accounts.total)} />
                <Stat label={t('admin.stats.verified')} value={formatNumber(accounts.verified)} />
                <Stat label={t('admin.stats.newThisWeek')} value={formatNumber(accounts.newThisWeek)} />
                <Stat label={t('admin.stats.suspended')} value={formatNumber(accounts.suspended)} />
                <Stat label={t('admin.stats.tokens')} value={formatNumber(accounts.tokens)} />
            </Group>

            <Group title={t('admin.stats.storageTitle')}>
                <Stat label={t('admin.stats.liveShares')} value={formatNumber(storage.liveShares)} />
                <Stat label={t('admin.stats.liveBytes')} value={formatSize(storage.liveBytes)} />
                <Stat
                    label={t('admin.stats.storedBytes')}
                    value={formatSize(storage.storedBytes)}
                    hint={t('admin.stats.storedBytesHint')}
                />
                <Stat label={t('admin.stats.uploading')} value={formatNumber(storage.uploading)} />
                <Stat label={t('admin.stats.liveDropboxes')} value={formatNumber(storage.liveDropboxes)} />
            </Group>

            <Group title={t('admin.stats.activityTitle')}>
                <Stat label={t('admin.stats.sharesToday')} value={formatNumber(activity.sharesToday)} />
                <Stat label={t('admin.stats.sharesThisWeek')} value={formatNumber(activity.sharesThisWeek)} />
                <Stat label={t('admin.stats.byAccountsThisWeek')} value={formatNumber(activity.byAccountsThisWeek)} />
                <Stat label={t('admin.stats.toDropboxesThisWeek')} value={formatNumber(activity.toDropboxesThisWeek)} />
                <Stat label={t('admin.stats.bytesThisWeek')} value={formatSize(activity.bytesThisWeek)} />
            </Group>
        </Layout>
    );
}

function Group({ title, children }: { title: string; children: React.ReactNode }) {
    return (
        <section className="space-y-3 pt-4">
            <Heading level={2} size="lg">
                {title}
            </Heading>
            <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">{children}</div>
        </section>
    );
}

function Stat({ label, value, hint }: { label: string; value: string; hint?: string }) {
    return (
        <Card size="sm">
            <Text size="sm">{label}</Text>
            <p className="mt-1 text-2xl font-semibold text-zinc-800 tabular-nums dark:text-white">{value}</p>
            {hint && (
                <Text size="sm" className="mt-1 text-xs">
                    {hint}
                </Text>
            )}
        </Card>
    );
}
