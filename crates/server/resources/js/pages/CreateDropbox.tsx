import { Button, Callout, Card, Input, Select, Text } from '@fluxui-dev/react';
import { InboxArrowDownIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { CopyButton } from '../components/CopyButton';
import { ErrorMessage } from '../components/ErrorMessage';
import { FormSection } from '../components/FormSection';
import { Layout } from '../components/Layout';
import { formatDate } from '../format';
import { useTransfer } from '../hooks';
import { defaultLifetime, lifetimes } from '../lifetimes';
import { type Limits, type Sending, useShared } from '../shared';
import { SignInForMore } from '../components/SignInForMore';
import { SignInPrompt } from '../components/SignInPrompt';

interface Props {
    maxExpiry: number;
    /** An account's limits, for a guest where signing in would raise theirs. */
    accountLimits: Limits | null;
    sending: Sending;
}

interface Created {
    id: string;
    uploadFragment: string;
    ownerFragment: string;
    expiresAt: string;
}

type State = { step: 'choosing'; error?: string } | { step: 'creating' } | { step: 'created'; dropbox: Created };

export default function CreateDropbox({ maxExpiry, accountLimits, sending }: Props) {
    const { t } = useTranslation();
    const { accounts } = useShared();
    const { pass } = sending;
    const needsUploadToken = pass === null && sending.needsUploadToken;
    const blocked = pass === null && sending.needsAccount && !needsUploadToken;
    const [state, setState] = useState<State>({ step: 'choosing' });
    const [expiresIn, setExpiresIn] = useState(() => defaultLifetime(maxExpiry));
    const [email, setEmail] = useState('');
    const [title, setTitle] = useState('');
    const [uploadToken, setUploadToken] = useState('');

    const run = useTransfer((report) => {
        switch (report.type) {
            case 'dropbox-created':
                return setState({ step: 'created', dropbox: report });
            case 'cancelled':
                return setState({ step: 'choosing' });
            case 'failed':
                return setState({ step: 'choosing', error: report.message });
        }
    });

    if (state.step === 'created') {
        return <CreatedDropbox dropbox={state.dropbox} notifies={email !== ''} />;
    }

    return (
        <Layout title={t('dropbox.title')} intro={t('dropbox.intro')}>
            <Head title={t('dropbox.title')} />
            {blocked ? (
                <SignInPrompt action="createDropbox" />
            ) : (
                <form
                    className="space-y-8"
                    onSubmit={(event) => {
                        event.preventDefault();
                        setState({ step: 'creating' });
                        run({
                            type: 'create-dropbox',
                            options: {
                                expiresIn,
                                email: email.trim() || null,
                                title: title.trim() || null,
                                uploadToken: pass ?? (uploadToken.trim() || null),
                            },
                        });
                    }}
                >
                    <FormSection title={t('dropbox.sections.details')}>
                        <Input
                            label={t('send.titleField')}
                            badge={t('send.titleBadge')}
                            descriptionTrailing={t('dropbox.titleDescription')}
                            placeholder={t('dropbox.titlePlaceholder')}
                            value={title}
                            maxLength={100}
                            autoComplete="off"
                            onValueChange={setTitle}
                        />
                        <Select
                            label={t('common.expiresAfter')}
                            descriptionTrailing={t('dropbox.expiresDescription')}
                            value={String(expiresIn)}
                            onValueChange={(value) => setExpiresIn(Number(value))}
                        >
                            {lifetimes(maxExpiry).map(({ seconds, label }) => (
                                <Select.Option key={seconds} value={seconds}>
                                    {label}
                                </Select.Option>
                            ))}
                        </Select>
                        {accountLimits && (
                            <SignInForMore
                                limits={{ maxSize: accountLimits.maxSize, maxExpiry }}
                                accountLimits={accountLimits}
                                only="expiry"
                            />
                        )}
                        {needsUploadToken && (
                            <Input
                                label={t('common.uploadToken')}
                                descriptionTrailing={
                                    accounts
                                        ? t('dropbox.uploadTokenDescriptionWithAccounts')
                                        : t('dropbox.uploadTokenDescription')
                                }
                                type="password"
                                required
                                value={uploadToken}
                                autoComplete="current-password"
                                onValueChange={setUploadToken}
                            />
                        )}
                    </FormSection>
                    <FormSection title={t('dropbox.sections.notifications')}>
                        <Input
                            label={t('common.email')}
                            badge={t('common.optional')}
                            descriptionTrailing={t('dropbox.emailDescription')}
                            type="email"
                            value={email}
                            autoComplete="email"
                            onValueChange={setEmail}
                        />
                    </FormSection>
                    {state.step === 'choosing' && state.error && <ErrorMessage>{state.error}</ErrorMessage>}
                    <Button
                        type="submit"
                        variant="primary"
                        icon={InboxArrowDownIcon}
                        loading={state.step === 'creating'}
                        className="w-full sm:w-auto"
                    >
                        {t('dropbox.create')}
                    </Button>
                </form>
            )}
        </Layout>
    );
}

function CreatedDropbox({ dropbox, notifies }: { dropbox: Created; notifies: boolean }) {
    const { t } = useTranslation();
    const base = `${window.location.origin}/d/${dropbox.id}`;
    const uploadLink = `${base}#${dropbox.uploadFragment}`;
    const ownerLink = `${base}/files#${dropbox.ownerFragment}`;

    return (
        <Layout
            title={t('dropbox.created.title')}
            intro={t(notifies ? 'dropbox.created.introWithEmail' : 'dropbox.created.intro', {
                date: formatDate(dropbox.expiresAt),
            })}
        >
            <Head title={t('dropbox.created.title')} />
            <Card>
                <Text variant="strong">{t('dropbox.created.forSenders')}</Text>
                <p data-testid="upload-link" className="mt-2 font-mono text-sm wrap-anywhere select-all">
                    {uploadLink}
                </p>
                <div className="mt-5 flex flex-wrap gap-3">
                    <CopyButton variant="primary" label={t('dropbox.created.copyForSenders')} text={uploadLink} />
                </div>
            </Card>
            <Card>
                <Text variant="strong">{t('dropbox.created.keepPrivate')}</Text>
                <p data-testid="owner-link" className="mt-2 font-mono text-sm wrap-anywhere select-all">
                    {ownerLink}
                </p>
                <Text className="mt-3">{t('dropbox.created.privateExplanation')}</Text>
                <div className="mt-5 flex flex-wrap gap-3">
                    <CopyButton label={t('dropbox.created.copyPrivate')} text={ownerLink} />
                    <Button onClick={() => window.location.assign(ownerLink)}>{t('common.openDropbox')}</Button>
                </div>
            </Card>
            <Callout variant="warning">{t('dropbox.created.warning')}</Callout>
        </Layout>
    );
}
