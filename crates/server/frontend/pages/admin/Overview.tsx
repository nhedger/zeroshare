import { Button, Card, Heading, Link, Text } from '@fluxui-dev/react';
import { ArrowRightIcon, CheckCircleIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import { BarChart } from 'echarts/charts';
import { GridComponent, TooltipComponent } from 'echarts/components';
import { type ECharts, init, use } from 'echarts/core';
import { CanvasRenderer } from 'echarts/renderers';
import { type ReactNode, type RefObject, useEffect, useRef, useState } from 'react';
import { type TFunction } from 'i18next';
import { useTranslation } from 'react-i18next';
import { AdminLayout } from '../../components/AdminLayout';
import { currentLocale, localize } from '../../i18n';
import { formatNumber, formatSize } from '../../lib/format';
import { type Shared, useShared } from '../../lib/shared';

interface Day {
    /** Such as `2026-12-20`, in UTC. */
    day: string;
    shares: number;
    bytes: number;
    downloads: number;
    downloadedBytes: number;
    /** The day's last hourly count of storage, or today's live total; null when none ran. */
    storedBytes: number | null;
}

interface SizeGroup extends Amount {
    /** In bytes, included. */
    from: number;
    /** In bytes, excluded; null for the largest group. */
    to: number | null;
}

interface Amount {
    shares: number;
    bytes: number;
}

interface Props {
    headline: {
        availableShares: number;
        availableBytes: number;
        storedBytes: number;
        sentThisWeek: number;
        bytesThisWeek: number;
        /** Null until a whole week before this one was counted. */
        sentLastWeek: number | null;
        bytesLastWeek: number | null;
        accounts: number;
        newAccountsThisWeek: number;
    };
    /** The last 30 days, oldest first. */
    days: Day[];
    /** The first day sends were counted, or null before the first one. */
    countingSince: string | null;
    storage: Record<Segment, Amount>;
    capacity: {
        downloadsThisWeek: number;
        /** The size of what downloads started for, which a download that stops early didn't use up. */
        downloadedThisWeek: number;
        /** Null until a whole week before this one was counted. */
        downloadsLastWeek: number | null;
        downloadedLastWeek: number | null;
        sizes: SizeGroup[];
        /** The largest uploaded share, if any. */
        largest: number | null;
        /** The largest share anyone may send. */
        limit: number;
    };
    topSenders: {
        accounts: (Amount & { id: number; email: string })[];
        addresses: (Amount & { ip: string })[];
    };
    others: {
        verifiedAccounts: number;
        liveDropboxes: number;
        byAccountsThisWeek: number;
        toDropboxesThisWeek: number;
    };
}

export default function Overview({ headline, days, countingSince, storage, capacity, topSenders, others }: Props) {
    const { t } = useTranslation();
    const { attention } = useShared();

    return (
        <AdminLayout title={t('admin.overview')}>
            <Head title={t('admin.title')} />

            {attention && <Attention {...attention} />}

            <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
                <Headline
                    label={t('admin.dashboard.available')}
                    value={formatNumber(headline.availableShares)}
                    detail={formatSize(headline.availableBytes)}
                />
                <Headline
                    label={t('admin.dashboard.stored')}
                    value={formatSize(headline.storedBytes)}
                    detail={t('admin.dashboard.storedDetail')}
                />
                <Headline
                    label={t('admin.dashboard.sentThisWeek')}
                    value={formatNumber(headline.sentThisWeek)}
                    detail={
                        headline.sentLastWeek === null
                            ? formatSize(headline.bytesThisWeek)
                            : t('admin.dashboard.vsLastWeek', {
                                  change: signed(headline.sentThisWeek - headline.sentLastWeek),
                              })
                    }
                />
                <Headline
                    label={t('admin.dashboard.accounts')}
                    value={formatNumber(headline.accounts)}
                    detail={t('admin.dashboard.newThisWeek', { change: signed(headline.newAccountsThisWeek) })}
                />
            </div>

            <Activity days={days} countingSince={countingSince} />

            <div className="grid gap-6 lg:grid-cols-2">
                <Storage storage={storage} />
                <TopSenders {...topSenders} />
            </div>

            <Capacity
                capacity={capacity}
                days={days}
                countingSince={countingSince}
                storedBytes={headline.storedBytes}
            />

            <Others {...others} />
        </AdminLayout>
    );
}

/** A number with its sign, such as +12 or −3, and 0 without one. */
function signed(value: number): string {
    return new Intl.NumberFormat(currentLocale(), { signDisplay: 'exceptZero' }).format(value);
}

/** A day such as `2026-12-20` in the page's language, as the server counts it: in UTC. */
function formatChartDay(day: string, options: Intl.DateTimeFormatOptions = {}): string {
    return new Intl.DateTimeFormat(currentLocale(), {
        day: 'numeric',
        month: 'short',
        timeZone: 'UTC',
        ...options,
    }).format(new Date(`${day}T00:00:00Z`));
}

/** What an admin should look at, each linking to the list that has it. Nothing shows when it's all clear. */
function Attention({ openReports, heldShares }: NonNullable<Shared['attention']>) {
    const { t } = useTranslation();
    const items = [
        {
            count: openReports,
            label: t('admin.dashboard.openReports', { count: openReports, n: formatNumber(openReports) }),
            href: '/admin/reports',
        },
        {
            count: heldShares,
            label: t('admin.dashboard.heldShares', { count: heldShares, n: formatNumber(heldShares) }),
            href: '/admin/shares?held=true',
        },
    ].filter((item) => item.count > 0);

    if (items.length === 0) {
        return (
            <Text className="flex items-center gap-2">
                <CheckCircleIcon variant="micro" className="size-4 text-accent-content" aria-hidden />
                {t('admin.dashboard.allClear')}
            </Text>
        );
    }

    return (
        <section aria-label={t('admin.dashboard.attention')} className="flex flex-wrap gap-2">
            {items.map((item) => (
                <Link
                    key={item.href}
                    href={localize(item.href)}
                    variant="ghost"
                    className="inline-flex items-center gap-2 rounded-lg border border-amber-300 bg-amber-50 px-3 py-2 text-sm font-medium text-amber-900 hover:bg-amber-100 dark:border-amber-400/30 dark:bg-amber-400/10 dark:text-amber-200 dark:hover:bg-amber-400/20"
                >
                    {item.label}
                    <ArrowRightIcon variant="micro" className="size-4" aria-hidden />
                </Link>
            ))}
        </section>
    );
}

function Headline({ label, value, detail }: { label: string; value: string; detail: string }) {
    return (
        <Card size="sm">
            <Text size="sm">{label}</Text>
            <p className="mt-1 text-3xl font-semibold text-zinc-800 tabular-nums dark:text-white">{value}</p>
            <Text size="sm" className="mt-1 tabular-nums">
                {detail}
            </Text>
        </Card>
    );
}

function Section({ title, aside, children }: { title: string; aside?: ReactNode; children: ReactNode }) {
    return (
        <section className="space-y-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
                <Heading level={2} size="lg">
                    {title}
                </Heading>
                {aside}
            </div>
            {children}
        </section>
    );
}

// The canvas renderer, since the SVG one writes style attributes the content security policy refuses.
use([BarChart, GridComponent, TooltipComponent, CanvasRenderer]);

/** Any CSS color, such as Tailwind's oklch ones, as the `rgba()` ECharts can lighten on hover. */
function resolveColor(color: string): string {
    const context = document.createElement('canvas').getContext('2d');
    if (!context) return color;
    context.fillStyle = color;
    context.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = context.getImageData(0, 0, 1, 1).data;
    return `rgba(${r}, ${g}, ${b}, ${(a ?? 255) / 255})`;
}

/** The chart's colors, read from the page's theme so they follow dark mode. */
function chartColors(element: HTMLElement) {
    const style = getComputedStyle(element);
    const dark = document.documentElement.classList.contains('dark');
    const color = (name: string) => resolveColor(style.getPropertyValue(name).trim());

    return {
        font: style.fontFamily,
        accent: color('--color-accent'),
        muted: color(dark ? '--color-zinc-400' : '--color-zinc-500'),
        line: color(dark ? '--color-zinc-600' : '--color-zinc-200'),
        tooltip: color(dark ? '--color-white' : '--color-zinc-900'),
        tooltipText: color(dark ? '--color-zinc-900' : '--color-white'),
    };
}

/** Whether the page is in dark mode, kept up to date as the admin switches it. */
function useDark(): boolean {
    const [dark, setDark] = useState(() => document.documentElement.classList.contains('dark'));

    useEffect(() => {
        const observer = new MutationObserver(() => setDark(document.documentElement.classList.contains('dark')));
        observer.observe(document.documentElement, { attributes: true, attributeFilter: ['class'] });
        return () => observer.disconnect();
    }, []);

    return dark;
}

/** An ECharts chart that fills its element, resizes with it, and is disposed with it. */
function useChart(): [RefObject<HTMLDivElement | null>, ECharts | null] {
    const ref = useRef<HTMLDivElement>(null);
    const [chart, setChart] = useState<ECharts | null>(null);

    useEffect(() => {
        const element = ref.current;
        if (!element) return;
        const instance = init(element);
        const observer = new ResizeObserver(() => instance.resize());
        observer.observe(element);
        setChart(instance);
        return () => {
            observer.disconnect();
            instance.dispose();
        };
    }, []);

    return [ref, chart];
}

interface Measure {
    key: string;
    label: string;
    /** Null for a day that wasn't counted, which isn't the same as nothing. */
    value: (day: Day) => number | null;
    format: (value: number) => string;
}

/** One bar a day for the last 30, a measure at a time, with the day under the pointer spelled out. */
function DailyChart({
    title,
    days,
    measures,
    note,
}: {
    title: string;
    days: Day[];
    measures: [Measure, ...Measure[]];
    note: string;
}) {
    const { t } = useTranslation();
    const [key, setKey] = useState(measures[0].key);
    const measure = measures.find((option) => option.key === key) ?? measures[0];
    const [ref, chart] = useChart();
    const dark = useDark();

    useEffect(() => {
        if (!chart || !ref.current) return;
        const colors = chartColors(ref.current);
        const values = days.map(measure.value);
        const still = matchMedia('(prefers-reduced-motion: reduce)').matches;

        chart.setOption({
            animation: !still,
            textStyle: { fontFamily: colors.font },
            grid: { top: 8, right: 0, bottom: 0, left: 0, outerBoundsMode: 'same', outerBoundsContain: 'axisLabel' },
            xAxis: {
                type: 'category',
                data: days.map((day) => day.day),
                axisTick: { show: false },
                axisLine: { lineStyle: { color: colors.line } },
                axisLabel: {
                    color: colors.muted,
                    fontSize: 12,
                    // Only the first and last day, at the chart's edges.
                    interval: (index: number) => index === 0 || index === days.length - 1,
                    alignMinLabel: 'left',
                    alignMaxLabel: 'right',
                    formatter: (day: string) => formatChartDay(day),
                },
            },
            yAxis: [
                {
                    type: 'value',
                    splitNumber: 2,
                    minInterval: 1,
                    axisLabel: {
                        // A scale over nothing but zeros says nothing.
                        show: values.some((value) => (value ?? 0) > 0),
                        color: colors.muted,
                        fontSize: 12,
                        formatter: (value: number) => measure.format(value),
                    },
                    splitLine: { lineStyle: { color: colors.line, type: 'dashed' } },
                },
                // The hatching's own scale, so it spans the chart's height whatever the values.
                { type: 'value', show: false, min: 0, max: 1 },
            ],
            tooltip: {
                trigger: 'axis',
                axisPointer: { type: 'shadow', z: 1, shadowStyle: { color: colors.line, opacity: 0.4 } },
                backgroundColor: colors.tooltip,
                borderWidth: 0,
                padding: [4, 8],
                textStyle: { color: colors.tooltipText, fontSize: 12, fontFamily: colors.font },
                formatter: (params: unknown) => {
                    const index = (params as { dataIndex: number }[])[0]?.dataIndex ?? 0;
                    const value = values[index] ?? null;
                    const day = formatChartDay(days[index]!.day, { weekday: 'short' });
                    const amount = value === null ? t('admin.dashboard.notCounted') : measure.format(value);
                    return `<b>${day}</b> · ${amount}`;
                },
            },
            series: [
                {
                    type: 'bar',
                    data: values.map((value) => value ?? 0),
                    barCategoryGap: '10%',
                    itemStyle: { color: colors.accent, borderRadius: [4, 4, 0, 0] },
                    emphasis: { itemStyle: { opacity: 0.8 } },
                },
                {
                    // Hatches the days that weren't counted, behind the bars, across the chart's height.
                    type: 'bar',
                    data: values.map((value) => (value === null ? 1 : 0)),
                    yAxisIndex: 1,
                    barGap: '-100%',
                    silent: true,
                    z: 0,
                    itemStyle: {
                        color: 'transparent',
                        decal: {
                            symbol: 'rect',
                            color: colors.line,
                            backgroundColor: 'transparent',
                            dashArrayX: [1, 0],
                            dashArrayY: [1, 4],
                            rotation: -Math.PI / 4,
                        },
                    },
                },
            ],
        });
    }, [chart, ref, days, measure, dark, t]);

    return (
        <Section
            title={title}
            aside={
                measures.length > 1 && (
                    <div role="group" aria-label={t('admin.dashboard.measure')} className="flex gap-1">
                        {measures.map((option) => (
                            <Button
                                key={option.key}
                                size="sm"
                                variant={measure.key === option.key ? 'filled' : 'ghost'}
                                aria-pressed={measure.key === option.key}
                                onClick={() => setKey(option.key)}
                            >
                                {option.label}
                            </Button>
                        ))}
                    </div>
                )
            }
        >
            <Card>
                <div ref={ref} className="h-48" aria-hidden />
                <Text size="sm" className="mt-3">
                    {note}
                </Text>

                <table className="sr-only">
                    <caption>{title}</caption>
                    <thead>
                        <tr>
                            <th scope="col">{t('admin.dashboard.day')}</th>
                            {measures.map((option) => (
                                <th key={option.key} scope="col">
                                    {option.label}
                                </th>
                            ))}
                        </tr>
                    </thead>
                    <tbody>
                        {days.map((day) => (
                            <tr key={day.day}>
                                <th scope="row">{formatChartDay(day.day, { year: 'numeric' })}</th>
                                {measures.map((option) => {
                                    const value = option.value(day);
                                    return (
                                        <td key={option.key}>
                                            {value === null ? t('admin.dashboard.notCounted') : option.format(value)}
                                        </td>
                                    );
                                })}
                            </tr>
                        ))}
                    </tbody>
                </table>
            </Card>
        </Section>
    );
}

/** Shares and bytes sent each day. Days before counting started have no data. */
function Activity({ days, countingSince }: { days: Day[]; countingSince: string | null }) {
    const { t } = useTranslation();
    const counted = (day: Day) => countingSince !== null && day.day >= countingSince;

    return (
        <DailyChart
            title={t('admin.dashboard.activity')}
            days={days}
            measures={[
                {
                    key: 'shares',
                    label: t('admin.dashboard.measures.shares'),
                    value: (day) => (counted(day) ? day.shares : null),
                    format: (value) => t('admin.dashboard.sharesCount', { count: value, n: formatNumber(value) }),
                },
                {
                    key: 'bytes',
                    label: t('admin.dashboard.measures.bytes'),
                    value: (day) => (counted(day) ? day.bytes : null),
                    format: formatSize,
                },
            ]}
            note={countingNote(t, countingSince)}
        />
    );
}

function countingNote(t: TFunction, countingSince: string | null): string {
    return countingSince === null
        ? t('admin.dashboard.countingNotStarted')
        : t('admin.dashboard.countingSince', { date: formatChartDay(countingSince, { year: 'numeric' }) });
}

/** A size with its sign, such as +1.2 GB, for a change in storage. */
function signedSize(bytes: number): string {
    // The same sign as the page's other changes.
    const sign = signed(Math.sign(bytes)).replace(/\d/g, '');
    return `${sign}${formatSize(Math.abs(bytes))}`;
}

/**
 * What the server costs to run: data downloaded, which object stores usually bill as egress, and
 * storage, over time and by share size.
 */
function Capacity({
    capacity,
    days,
    countingSince,
    storedBytes,
}: {
    capacity: Props['capacity'];
    days: Day[];
    countingSince: string | null;
    storedBytes: number;
}) {
    const { t } = useTranslation();
    const counted = (day: Day) => countingSince !== null && day.day >= countingSince;
    // The earliest stored total in the chart, to show how storage grew since.
    const first = days.find((day) => day.storedBytes !== null && day !== days.at(-1));
    const downloadChange =
        capacity.downloadedLastWeek === null
            ? null
            : t('admin.dashboard.vsLastWeek', {
                  change: signedSize(capacity.downloadedThisWeek - capacity.downloadedLastWeek),
              });

    return (
        <section className="space-y-4">
            <Heading level={2} size="lg">
                {t('admin.dashboard.capacity')}
            </Heading>
            <div className="grid gap-3 sm:grid-cols-3">
                <Headline
                    label={t('admin.dashboard.downloadedThisWeek')}
                    value={formatSize(capacity.downloadedThisWeek)}
                    detail={[
                        t('admin.dashboard.downloadsCount', {
                            count: capacity.downloadsThisWeek,
                            n: formatNumber(capacity.downloadsThisWeek),
                        }),
                        downloadChange,
                    ]
                        .filter(Boolean)
                        .join(' · ')}
                />
                <Headline
                    label={t('admin.dashboard.storageGrowth')}
                    value={first?.storedBytes == null ? '—' : signedSize(storedBytes - first.storedBytes)}
                    detail={
                        first === undefined
                            ? t('admin.dashboard.storageGrowthPending')
                            : t('admin.dashboard.since', { date: formatChartDay(first.day) })
                    }
                />
                <Headline
                    label={t('admin.dashboard.largest')}
                    value={capacity.largest === null ? '—' : formatSize(capacity.largest)}
                    detail={t('admin.dashboard.limit', { size: formatSize(capacity.limit) })}
                />
            </div>

            <DailyChart
                title={t('admin.dashboard.overTime')}
                days={days}
                measures={[
                    {
                        key: 'downloaded',
                        label: t('admin.dashboard.measures.downloaded'),
                        value: (day) => (counted(day) ? day.downloadedBytes : null),
                        format: formatSize,
                    },
                    {
                        key: 'stored',
                        label: t('admin.dashboard.measures.stored'),
                        value: (day) => day.storedBytes,
                        format: formatSize,
                    },
                ]}
                note={t('admin.dashboard.overTimeHint')}
            />

            <Sizes sizes={capacity.sizes} />
        </section>
    );
}

/** How many stored shares fall in each size group, to see whether the size limit fits. */
function Sizes({ sizes }: { sizes: Props['capacity']['sizes'] }) {
    const { t } = useTranslation();
    const max = Math.max(1, ...sizes.map((size) => size.shares));
    const label = ({ from, to }: SizeGroup) =>
        to === null
            ? t('admin.dashboard.sizeFrom', { size: formatSize(from) })
            : from === 0
              ? t('admin.dashboard.sizeUnder', { size: formatSize(to) })
              : t('admin.dashboard.sizeBetween', { from: formatSize(from), to: formatSize(to) });

    return (
        <Section title={t('admin.dashboard.sizes')}>
            <Card className="space-y-4">
                <dl className="space-y-3">
                    {sizes.map((size) => (
                        <div key={size.from} className="grid grid-cols-[7rem_1fr_auto] items-center gap-3 text-sm">
                            <dt className="text-zinc-800 tabular-nums dark:text-white">{label(size)}</dt>
                            <div className="h-3" aria-hidden>
                                <div
                                    className={`h-full rounded-e-[4px] ${size.shares === 0 ? 'w-[2px] bg-zinc-200 dark:bg-zinc-700' : 'min-w-1 bg-accent'}`}
                                    style={size.shares === 0 ? undefined : { width: `${(size.shares / max) * 100}%` }}
                                />
                            </div>
                            <Amounts amount={size} />
                        </div>
                    ))}
                </dl>
                <Text size="sm">{t('admin.dashboard.sizesHint')}</Text>
            </Card>
        </Section>
    );
}

type Segment = 'available' | 'held' | 'expired' | 'uploading';

/** The categorical palette's first four slots, in a fixed order, so each kind keeps its color. */
const SEGMENTS: { key: Segment; color: string }[] = [
    { key: 'available', color: 'bg-[#257de0] dark:bg-[#338ced]' },
    { key: 'held', color: 'bg-[#f47230] dark:bg-[#e76624]' },
    { key: 'expired', color: 'bg-[#00b894] dark:bg-[#00a888]' },
    { key: 'uploading', color: 'bg-[#f2a600] dark:bg-[#d28e05]' },
];

/** What the bucket holds, split by what happens to it next. */
function Storage({ storage }: { storage: Props['storage'] }) {
    const { t } = useTranslation();
    const total = SEGMENTS.reduce((sum, { key }) => sum + storage[key].bytes, 0);

    return (
        <Section title={t('admin.dashboard.storage')}>
            <Card className="space-y-4">
                {total > 0 ? (
                    <div className="flex h-3 gap-[2px]" aria-hidden>
                        {SEGMENTS.filter(({ key }) => storage[key].bytes > 0).map(({ key, color }) => (
                            <div
                                key={key}
                                className={`${color} min-w-1 first:rounded-s-[4px] last:rounded-e-[4px]`}
                                style={{ flexGrow: storage[key].bytes }}
                            />
                        ))}
                    </div>
                ) : (
                    <div className="h-3 rounded-[4px] bg-zinc-100 dark:bg-zinc-700" aria-hidden />
                )}
                <dl className="space-y-2">
                    {SEGMENTS.map(({ key, color }) => (
                        <div key={key} className="flex gap-2 text-sm">
                            <span className={`mt-1.5 size-2.5 shrink-0 rounded-[2px] ${color}`} aria-hidden />
                            <dt className="min-w-0 flex-1 text-zinc-800 dark:text-white">
                                {t(`admin.dashboard.segments.${key}`)}
                            </dt>
                            <Amounts amount={storage[key]} />
                        </div>
                    ))}
                </dl>
                <Text size="sm">{t('admin.dashboard.storageHint')}</Text>
            </Card>
        </Section>
    );
}

/** Who sent the most this week, by account and by address, linking to what they sent. */
function TopSenders({ accounts, addresses }: Props['topSenders']) {
    const { t } = useTranslation();

    return (
        <Section title={t('admin.dashboard.topSenders')}>
            <Card className="space-y-4">
                <SenderList title={t('admin.dashboard.byAccount')}>
                    {accounts.map((sender) => (
                        <Sender
                            key={sender.id}
                            href={`/admin/accounts/${sender.id}`}
                            name={sender.email}
                            amount={sender}
                        />
                    ))}
                </SenderList>
                <SenderList title={t('admin.dashboard.byAddress')}>
                    {addresses.map((sender) => (
                        <Sender
                            key={sender.ip}
                            href={`/admin/shares?ip=${encodeURIComponent(sender.ip)}`}
                            name={sender.ip}
                            amount={sender}
                            mono
                        />
                    ))}
                </SenderList>
                <Text size="sm">{t('admin.dashboard.topSendersHint')}</Text>
            </Card>
        </Section>
    );
}

function SenderList({ title, children }: { title: string; children: ReactNode[] }) {
    const { t } = useTranslation();

    return (
        <div>
            <Text size="sm" variant="strong">
                {title}
            </Text>
            {children.length === 0 ? (
                <Text size="sm" className="mt-1">
                    {t('admin.dashboard.noSenders')}
                </Text>
            ) : (
                <ol className="mt-1 divide-y divide-zinc-900/5 dark:divide-white/10">{children}</ol>
            )}
        </div>
    );
}

function Sender({ href, name, amount, mono }: { href: string; name: string; amount: Amount; mono?: boolean }) {
    return (
        <li className="flex gap-3 py-1.5 text-sm">
            <Link
                href={localize(href)}
                variant="ghost"
                className={`min-w-0 flex-1 truncate ${mono ? 'font-mono text-[13px]' : ''}`}
            >
                {name}
            </Link>
            <Amounts amount={amount} as="span" />
        </li>
    );
}

/** A size, with the number of shares it's in beneath. */
function Amounts({ amount, as: Tag = 'dd' }: { amount: Amount; as?: 'dd' | 'span' }) {
    const { t } = useTranslation();

    return (
        <Tag className="shrink-0 text-end whitespace-nowrap tabular-nums">
            <span className="block font-medium text-zinc-800 dark:text-white">{formatSize(amount.bytes)}</span>
            <span className="block text-xs text-zinc-500 dark:text-zinc-400">
                {t('admin.dashboard.sharesCount', { count: amount.shares, n: formatNumber(amount.shares) })}
            </span>
        </Tag>
    );
}

/** The rest, which matters less often. */
function Others({ verifiedAccounts, liveDropboxes, byAccountsThisWeek, toDropboxesThisWeek }: Props['others']) {
    const { t } = useTranslation();
    const rows: [string, number][] = [
        [t('admin.dashboard.verifiedAccounts'), verifiedAccounts],
        [t('admin.dashboard.liveDropboxes'), liveDropboxes],
        [t('admin.dashboard.byAccountsThisWeek'), byAccountsThisWeek],
        [t('admin.dashboard.toDropboxesThisWeek'), toDropboxesThisWeek],
    ];

    return (
        <Section title={t('admin.dashboard.more')}>
            <dl className="grid gap-x-8 sm:grid-cols-2">
                {rows.map(([label, value]) => (
                    <div
                        key={label}
                        className="flex items-baseline justify-between gap-4 border-b border-zinc-900/5 py-2 text-sm dark:border-white/10"
                    >
                        <dt className="text-zinc-500 dark:text-zinc-400">{label}</dt>
                        <dd className="font-medium tabular-nums">{formatNumber(value)}</dd>
                    </div>
                ))}
            </dl>
        </Section>
    );
}
