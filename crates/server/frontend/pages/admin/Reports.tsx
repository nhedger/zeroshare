import { Badge, Button, Callout, Heading, Text } from '@fluxui-dev/react';
import {
    ArrowTopRightOnSquareIcon,
    ArrowUturnLeftIcon,
    CheckIcon,
    FlagIcon,
    LockClosedIcon,
    LockOpenIcon,
    NoSymbolIcon,
    TrashIcon,
} from '@fluxui-dev/react/icons';
import { Head, router } from '@inertiajs/react';
import { type TFunction } from 'i18next';
import { useTranslation } from 'react-i18next';
import { AdminLayout } from '../../components/AdminLayout';
import { CopyButton } from '../../components/CopyButton';
import { formatDate, formatNumber, formatSize } from '../../lib/format';
import { useShared } from '../../lib/shared';
import type { AbuseCategory, ClaimantRole } from '../../transfer/messages';
import { localize } from '../../i18n';
import { confirmAction } from '../../lib/confirm';

const FEDPOL_FORM = 'https://www.fedpol.admin.ch/en/reporting-illegal-pornography';

interface AbuseReport {
    id: number;
    category: AbuseCategory;
    /** The share's full link and what the reporter wrote, until the report is resolved. */
    link: string | null;
    passphrase: string | null;
    description: string | null;
    reporterEmail: string | null;
    claimantRole: ClaimantRole | null;
    rightsHolder: string | null;
    work: string | null;
    senderEmail: string | null;
    sender: { id: number; email: string; isAdmin: boolean; suspended: boolean } | null;
    share: {
        id: string;
        title: string | null;
        size: number;
        downloads: number;
        maxDownloads: number | null;
        available: boolean;
        heldAt: string | null;
        expiresAt: string;
        createdAt: string;
    } | null;
    createdAt: string;
    resolvedAt: string | null;
}

export default function Reports({ reports }: { reports: AbuseReport[] }) {
    const { t } = useTranslation();
    const open = reports.filter((report) => report.resolvedAt === null);
    const resolved = reports.filter((report) => report.resolvedAt !== null);

    return (
        <AdminLayout title={t('admin.reports.title')}>
            <Head title={t('admin.reports.title')} />

            <section className="space-y-4">
                <Heading level={2}>{t('admin.reports.openTitle')}</Heading>
                {open.length === 0 ? (
                    <Text>{t('admin.reports.noneOpen')}</Text>
                ) : (
                    open.map((report) => <ReportCard key={report.id} report={report} />)
                )}
            </section>

            {resolved.length > 0 && (
                <section className="space-y-4">
                    <Heading level={2}>{t('admin.reports.resolvedTitle')}</Heading>
                    {resolved.map((report) => (
                        <ReportCard key={report.id} report={report} />
                    ))}
                </section>
            )}
        </AdminLayout>
    );
}

/** What fedpol needs about a report, in the admin's language, to paste into their form. */
function detailsForFedpol(report: AbuseReport, link: string, site: string, t: TFunction): string {
    const { share, sender, senderEmail } = report;
    const label = (key: string) => t(`admin.reports.childAbuse.${key}` as 'admin.reports.childAbuse.link');
    const details = [
        `${label('link')}: ${link}`,
        report.passphrase && `${label('passphrase')}: ${report.passphrase}`,
        `${label('reported')}: ${formatDate(report.createdAt)}`,
        report.description && `${label('description')}: ${report.description}`,
        share &&
            `${label('share')}: ${t('admin.reports.shareDetails', {
                size: formatSize(share.size),
                downloads: formatNumber(share.downloads),
                created: formatDate(share.createdAt),
                expires: formatDate(share.expiresAt),
            })}`,
        `${label('sender')}: ${sender?.email ?? senderEmail ?? label('guest')}`,
    ];

    const filled = details.filter((line): line is string => typeof line === 'string' && line !== '');

    return [t('admin.reports.childAbuse.intro', { site }), '', ...filled].join('\n');
}

function ReportCard({ report }: { report: AbuseReport }) {
    const { t } = useTranslation();
    const { share, sender, link } = report;
    const options = { preserveScroll: true };
    const isChildAbuse = report.category === 'child_sexual_abuse';
    const site = useShared().brand?.name ?? location.host;

    const actions = (
        <>
            {share &&
                (share.heldAt ? (
                    <Button
                        size="sm"
                        icon={LockOpenIcon}
                        onClick={async () => {
                            if (
                                await confirmAction({
                                    message: t('admin.reports.confirmRelease'),
                                    action: t('admin.reports.release'),
                                })
                            ) {
                                router.delete(`/admin/shares/${share.id}/hold`, options);
                            }
                        }}
                    >
                        {t('admin.reports.release')}
                    </Button>
                ) : (
                    <Button
                        size="sm"
                        icon={LockClosedIcon}
                        onClick={() => router.post(`/admin/shares/${share.id}/hold`, {}, options)}
                    >
                        {t('admin.reports.hold')}
                    </Button>
                ))}
            {share && (
                <Button
                    size="sm"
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
                            router.delete(`/admin/shares/${share.id}`, options);
                        }
                    }}
                >
                    {t('admin.reports.deleteShare')}
                </Button>
            )}
            {sender && !sender.isAdmin && !sender.suspended && (
                <>
                    <Button
                        size="sm"
                        icon={NoSymbolIcon}
                        onClick={async () => {
                            if (
                                await confirmAction({
                                    message: t('admin.account.confirmSuspend', { email: sender.email }),
                                    action: t('admin.account.suspend'),
                                    danger: true,
                                })
                            ) {
                                router.post(`/admin/accounts/${sender.id}/suspension`, {}, options);
                            }
                        }}
                    >
                        {t('admin.account.suspend')}
                    </Button>
                    <Button
                        size="sm"
                        icon={NoSymbolIcon}
                        onClick={async () => {
                            if (
                                await confirmAction({
                                    message: t('admin.account.confirmSuspendQuietly', { email: sender.email }),
                                    action: t('admin.account.suspendQuietly'),
                                    danger: true,
                                })
                            ) {
                                router.post(`/admin/accounts/${sender.id}/suspension`, { notify: false }, options);
                            }
                        }}
                    >
                        {t('admin.account.suspendQuietly')}
                    </Button>
                </>
            )}
            {report.resolvedAt ? (
                <Button
                    size="sm"
                    variant="ghost"
                    icon={ArrowUturnLeftIcon}
                    onClick={() => router.delete(`/admin/reports/${report.id}/resolution`, options)}
                >
                    {t('admin.reports.reopen')}
                </Button>
            ) : (
                <Button
                    size="sm"
                    variant="ghost"
                    icon={CheckIcon}
                    onClick={() => router.post(`/admin/reports/${report.id}/resolution`, {}, options)}
                >
                    {t('admin.reports.resolve')}
                </Button>
            )}
        </>
    );

    return (
        <Callout
            variant={isChildAbuse && report.resolvedAt === null ? 'danger' : 'secondary'}
            icon={FlagIcon}
            heading={t(`report.categories.${report.category}`)}
            actions={actions}
        >
            <div className="space-y-4">
                <Callout.Text>
                    {t('admin.reports.reportedOn', { date: formatDate(report.createdAt) })}
                    {report.resolvedAt &&
                        ` · ${t('admin.reports.resolvedOn', { date: formatDate(report.resolvedAt) })}`}
                </Callout.Text>

                {isChildAbuse && report.resolvedAt === null && (
                    <div>
                        <Callout.Text className="font-medium">{t('admin.reports.childAbuse.title')}</Callout.Text>
                        <Callout.Text className="mt-1">
                            <ol className="list-decimal space-y-1 pl-5">
                                <li>{t('admin.reports.childAbuse.check')}</li>
                                <li>{t('admin.reports.childAbuse.hold')}</li>
                                <li>{t('admin.reports.childAbuse.quiet')}</li>
                                <li>
                                    {t('admin.reports.childAbuse.report')}{' '}
                                    <Callout.Link href={FEDPOL_FORM} external>
                                        {t('admin.reports.childAbuse.fedpol')}
                                    </Callout.Link>
                                </li>
                                <li>{t('admin.reports.childAbuse.delete')}</li>
                            </ol>
                        </Callout.Text>
                    </div>
                )}

                {report.category === 'copyright' && report.resolvedAt === null && (
                    <Callout.Text>{t('admin.reports.copyright.proof')}</Callout.Text>
                )}

                {link ? (
                    <div className="space-y-2">
                        {isChildAbuse ? (
                            // Not a link, so that nobody opens it by accident: it's for fedpol.
                            <>
                                <Callout.Text className="font-mono break-all">{link}</Callout.Text>
                                <div className="flex flex-wrap gap-2">
                                    <CopyButton text={link} label={t('admin.reports.childAbuse.copyLink')} />
                                    <CopyButton
                                        text={detailsForFedpol(report, link, site, t)}
                                        label={t('admin.reports.childAbuse.copyForFedpol')}
                                    />
                                </div>
                            </>
                        ) : (
                            <Callout.Link href={link} external className="inline-flex items-center gap-1 break-all">
                                {link}
                                <ArrowTopRightOnSquareIcon className="size-4 shrink-0" />
                            </Callout.Link>
                        )}
                        {report.passphrase && (
                            <Callout.Text>
                                {t('admin.reports.passphrase', { passphrase: report.passphrase })}
                            </Callout.Text>
                        )}
                        {report.description && (
                            <Callout.Text className="whitespace-pre-line">{report.description}</Callout.Text>
                        )}
                        {report.claimantRole && (
                            <Callout.Text>
                                {t(
                                    report.claimantRole === 'rights_holder'
                                        ? 'admin.reports.copyright.byHolder'
                                        : 'admin.reports.copyright.byRepresentative',
                                    { holder: report.rightsHolder },
                                )}
                            </Callout.Text>
                        )}
                        {report.work && (
                            <Callout.Text className="whitespace-pre-line">
                                {t('admin.reports.copyright.work', { work: report.work })}
                            </Callout.Text>
                        )}
                        <Callout.Text>
                            {report.reporterEmail
                                ? t('admin.reports.reporter', { email: report.reporterEmail })
                                : t('admin.reports.anonymous')}
                        </Callout.Text>
                    </div>
                ) : (
                    <Callout.Text>{t('admin.reports.cleared')}</Callout.Text>
                )}

                <div className="space-y-1">
                    {share ? (
                        <>
                            <Callout.Text className="font-medium">
                                {share.title ?? share.id}{' '}
                                {share.heldAt ? (
                                    <Badge size="sm" color="amber">
                                        {t('admin.reports.held')}
                                    </Badge>
                                ) : (
                                    !share.available && <Badge size="sm">{t('admin.reports.unavailable')}</Badge>
                                )}
                            </Callout.Text>
                            <Callout.Text>
                                {t('admin.reports.shareDetails', {
                                    size: formatSize(share.size),
                                    downloads: formatNumber(share.downloads),
                                    created: formatDate(share.createdAt),
                                    expires: formatDate(share.expiresAt),
                                })}
                            </Callout.Text>
                        </>
                    ) : (
                        <Callout.Text>{t('admin.reports.shareGone')}</Callout.Text>
                    )}
                    <Callout.Text>
                        {sender ? (
                            <>
                                {t('admin.reports.sentBy')}{' '}
                                <Callout.Link href={localize(`/admin/accounts/${sender.id}`)}>
                                    {sender.email}
                                </Callout.Link>
                                {sender.suspended && (
                                    <Badge size="sm" color="red" className="ml-2">
                                        {t('admin.badges.suspended')}
                                    </Badge>
                                )}
                            </>
                        ) : report.senderEmail ? (
                            t('admin.reports.sentByDeleted', { email: report.senderEmail })
                        ) : (
                            t('admin.reports.sentByGuest')
                        )}
                    </Callout.Text>
                </div>
            </div>
        </Callout>
    );
}
