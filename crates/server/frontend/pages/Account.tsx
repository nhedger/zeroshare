import { Button, Callout, Card, Heading, Input, Text } from '@fluxui-dev/react';
import { InboxIcon, TrashIcon } from '@fluxui-dev/react/icons';
import { Form, Head, router, usePage } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { CopyButton } from '../components/CopyButton';
import { Layout } from '../components/Layout';
import { forgetDropbox, savedDropboxes } from '../lib/dropboxes';
import { formatDate } from '../lib/format';
import { confirmAction } from '../lib/confirm';

interface Props {
    account: { name: string | null; email: string; provider: string | null };
    dropboxes: {
        id: string;
        title: string | null;
        uploads: number;
        notifies: boolean;
        createdAt: string;
        expiresAt: string;
    }[];
    tokens: { id: number; name: string; createdAt: string; lastUsedAt: string | null }[];
}

export default function Account({ account, dropboxes, tokens }: Props) {
    const { t } = useTranslation();
    const [saved] = useState(savedDropboxes);
    const { token } = usePage().flash;

    return (
        <Layout title={t('account.title')} intro={account.email}>
            <Head title={t('account.title')} />

            <Section title={t('account.dropboxes.title')} description={t('account.dropboxes.description')}>
                {dropboxes.length === 0 ? (
                    <Text>{t('account.dropboxes.empty')}</Text>
                ) : (
                    dropboxes.map((dropbox) => {
                        const links = saved.get(dropbox.id);

                        return (
                            <Row
                                key={dropbox.id}
                                title={
                                    <>
                                        {dropbox.title ?? <span className="font-mono">{dropbox.id}</span>} ·{' '}
                                        {t('account.dropboxes.uploads', { count: dropbox.uploads })}
                                    </>
                                }
                                details={[
                                    t(
                                        dropbox.notifies
                                            ? 'account.dropboxes.detailsNotifies'
                                            : 'account.dropboxes.details',
                                        {
                                            created: formatDate(dropbox.createdAt),
                                            expires: formatDate(dropbox.expiresAt),
                                        },
                                    ),
                                    links ? null : t('account.dropboxes.notSaved'),
                                ]
                                    .filter(Boolean)
                                    .join(' ')}
                                actions={
                                    links && (
                                        <>
                                            <Button
                                                size="sm"
                                                variant="ghost"
                                                icon={InboxIcon}
                                                onClick={() => window.location.assign(links.ownerLink)}
                                            >
                                                {t('common.openDropbox')}
                                            </Button>
                                            {links.uploadLink && (
                                                <CopyButton
                                                    size="sm"
                                                    variant="ghost"
                                                    label={t('dropbox.created.copyForSenders')}
                                                    text={links.uploadLink}
                                                />
                                            )}
                                        </>
                                    )
                                }
                                onDelete={() =>
                                    remove(
                                        `/account/dropboxes/${dropbox.id}`,
                                        t('account.dropboxes.confirmDelete'),
                                        t('common.delete'),
                                        () => forgetDropbox(dropbox.id),
                                    )
                                }
                            />
                        );
                    })
                )}
            </Section>

            <Section
                title={t('account.tokens.title')}
                description={t('account.tokens.description', { variable: 'ZEROSHARE_TOKEN' })}
            >
                {typeof token === 'string' && (
                    <Callout variant="success">
                        <Text variant="strong">{t('account.tokens.newToken')}</Text>
                        <p className="mt-2 font-mono text-sm wrap-anywhere select-all">{token}</p>
                        <div className="mt-3">
                            <CopyButton label={t('account.tokens.copy')} text={token} />
                        </div>
                    </Callout>
                )}
                {tokens.map((apiToken) => (
                    <Row
                        key={apiToken.id}
                        title={apiToken.name}
                        details={
                            apiToken.lastUsedAt
                                ? t('account.tokens.usedDetails', {
                                      created: formatDate(apiToken.createdAt),
                                      lastUsed: formatDate(apiToken.lastUsedAt),
                                  })
                                : t('account.tokens.unusedDetails', { created: formatDate(apiToken.createdAt) })
                        }
                        deleteLabel={t('account.tokens.revoke')}
                        onDelete={() =>
                            remove(
                                `/account/tokens/${apiToken.id}`,
                                t('account.tokens.confirmRevoke', { name: apiToken.name }),
                                t('account.tokens.revoke'),
                            )
                        }
                    />
                ))}
                <Form action="/account/tokens" method="post" resetOnSuccess className="flex flex-wrap items-end gap-3">
                    <Input
                        label={t('account.tokens.name')}
                        name="name"
                        placeholder={t('account.tokens.namePlaceholder')}
                        required
                        className="flex-1"
                    />
                    <Button type="submit">{t('account.tokens.create')}</Button>
                </Form>
            </Section>

            <Section title={t('account.name.title')}>
                <Form action="/account" method="put" className="flex flex-wrap items-end gap-3">
                    <Input
                        label={t('account.name.label')}
                        badge={t('common.optional')}
                        name="name"
                        defaultValue={account.name ?? ''}
                        autoComplete="name"
                        className="flex-1"
                    />
                    <Button type="submit">{t('account.name.save')}</Button>
                </Form>
            </Section>

            <Section title={t('account.delete.title')} description={t('account.delete.description')}>
                <Form action="/account" method="delete" className="flex flex-wrap items-end gap-3">
                    <Input
                        label={t('account.delete.confirmLabel')}
                        name="email"
                        type="email"
                        placeholder={account.email}
                        autoComplete="off"
                        required
                        className="flex-1"
                    />
                    <Button type="submit" variant="danger" icon={TrashIcon}>
                        {t('account.delete.button')}
                    </Button>
                </Form>
            </Section>
        </Layout>
    );
}

function Section({ title, description, children }: { title: string; description?: string; children: ReactNode }) {
    return (
        <section className="space-y-4 pt-4">
            <div>
                <Heading level={2} size="lg">
                    {title}
                </Heading>
                {description && <Text className="mt-1">{description}</Text>}
            </div>
            {children}
        </section>
    );
}

function Row({
    title,
    details,
    actions,
    deleteLabel,
    onDelete,
}: {
    title: ReactNode;
    details: string;
    /** Buttons before the delete button. */
    actions?: ReactNode;
    deleteLabel?: string;
    onDelete: () => void;
}) {
    const { t } = useTranslation();

    return (
        <Card size="sm" className="flex flex-wrap items-center justify-between gap-3">
            <div className="min-w-0">
                <Text variant="strong" className="flex flex-wrap items-center gap-2">
                    {title}
                </Text>
                <Text size="sm">{details}</Text>
            </div>
            <div className="flex flex-wrap items-center gap-1">
                {actions}
                <Button size="sm" variant="ghost" icon={TrashIcon} onClick={onDelete}>
                    {deleteLabel ?? t('common.delete')}
                </Button>
            </div>
        </Card>
    );
}

async function remove(url: string, question: string, action: string, onSuccess?: () => void) {
    if (await confirmAction({ message: question, action, danger: true })) {
        router.delete(url, { preserveScroll: true, onSuccess });
    }
}
