import { Button, Callout, Checkbox, Input, Radio, Select, Text, Textarea } from '@fluxui-dev/react';
import { FlagIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { ErrorMessage } from '../components/ErrorMessage';
import { FormSection } from '../components/FormSection';
import { Layout } from '../components/Layout';
import { useFragment, useTransfer } from '../lib/hooks';
import type { AbuseCategory, ClaimantRole } from '../transfer/messages';

// Likeliest first. Child abuse isn't first, so that it's not picked by accident: those shares
// are held and forwarded to the police without anyone opening them.
export const CATEGORIES: AbuseCategory[] = [
    'phishing',
    'malware',
    'copyright',
    'harassment',
    'child_sexual_abuse',
    'other',
];

type State = { step: 'writing'; error?: string } | { step: 'sending' } | { step: 'sent' };

/** Reads a share's link, which must carry its key, or returns null. */
function parseLink(link: string): { shareId: string; fragment: string } | null {
    try {
        const url = new URL(link.trim());
        const shareId = /^\/s\/([A-Za-z0-9]+)$/.exec(url.pathname)?.[1];
        const fragment = url.hash.slice(1);
        if (url.origin !== location.origin || !shareId || fragment === '' || fragment.startsWith('delete.')) {
            return null;
        }

        return { shareId, fragment };
    } catch {
        return null;
    }
}

/** Whether the text is a share's link that lost its key, the part after `#`. */
function lacksKey(link: string): boolean {
    try {
        const url = new URL(link.trim());

        return /^\/s\/[A-Za-z0-9]+$/.test(url.pathname) && url.hash.length <= 1;
    } catch {
        return false;
    }
}

export default function Report() {
    const { t } = useTranslation();
    // A share page links here with its own link in the fragment, which browsers never send.
    const given = useFragment();
    const [link, setLink] = useState(() => (given ? decodeURIComponent(given) : ''));
    const [passphrase, setPassphrase] = useState('');
    const [category, setCategory] = useState<AbuseCategory | ''>('');
    const [description, setDescription] = useState('');
    const [email, setEmail] = useState('');
    const [role, setRole] = useState<ClaimantRole | ''>('');
    const [rightsHolder, setRightsHolder] = useState('');
    const [work, setWork] = useState('');
    const [declared, setDeclared] = useState(false);
    const [state, setState] = useState<State>({ step: 'writing' });
    const copyright = category === 'copyright';

    const run = useTransfer((report) => {
        switch (report.type) {
            case 'abuse-report-sent':
                return setState({ step: 'sent' });
            case 'cancelled':
                return setState({ step: 'writing' });
            case 'failed':
                return setState({ step: 'writing', error: report.message });
        }
    });

    if (state.step === 'sent') {
        return (
            <Layout title={t('report.sentTitle')} intro={t('report.sentIntro')}>
                <Head title={t('report.title')} />
            </Layout>
        );
    }

    return (
        <Layout title={t('report.title')} intro={t('report.intro')}>
            <Head title={t('report.title')} />
            <form
                className="space-y-8"
                onSubmit={(event) => {
                    event.preventDefault();
                    const parsed = parseLink(link);
                    if (!parsed) {
                        return setState({ step: 'writing', error: t('report.badLink') });
                    }
                    if (category === '') {
                        return setState({ step: 'writing', error: t('report.noCategory') });
                    }
                    if (copyright && (role === '' || !declared)) {
                        return setState({ step: 'writing', error: t('report.copyright.incomplete') });
                    }
                    setState({ step: 'sending' });
                    run({
                        type: 'send-abuse-report',
                        draft: {
                            ...parsed,
                            link: link.trim(),
                            passphrase: passphrase || null,
                            category,
                            description: description.trim(),
                            email: email.trim() || null,
                            claim:
                                copyright && role !== ''
                                    ? { role, rightsHolder: rightsHolder.trim(), work: work.trim() }
                                    : null,
                        },
                    });
                }}
            >
                <FormSection title={t('report.sections.share')}>
                    <Input
                        label={t('report.link')}
                        descriptionTrailing={t('report.linkDescription')}
                        required
                        value={link}
                        autoComplete="off"
                        onValueChange={setLink}
                    />
                    {lacksKey(link) && <Callout variant="warning" text={t('report.missingKey')} />}
                    <Input
                        label={t('report.passphrase')}
                        badge={t('common.optional')}
                        descriptionTrailing={t('report.passphraseDescription')}
                        type="password"
                        value={passphrase}
                        autoComplete="off"
                        onValueChange={setPassphrase}
                    />
                    <Select
                        label={t('report.category')}
                        placeholder={t('report.chooseCategory')}
                        value={category}
                        onValueChange={(value) => setCategory(value as AbuseCategory)}
                    >
                        {CATEGORIES.map((value) => (
                            <Select.Option key={value} value={value}>
                                {t(`report.categories.${value}`)}
                            </Select.Option>
                        ))}
                    </Select>
                    {category === 'child_sexual_abuse' && (
                        <Callout variant="secondary" text={t('report.childAbuseNote')} />
                    )}
                    <Textarea
                        label={t('report.description')}
                        badge={t('common.optional')}
                        value={description}
                        maxLength={2000}
                        onValueChange={setDescription}
                    />
                </FormSection>
                {copyright && (
                    <FormSection title={t('report.copyright.title')}>
                        <Callout variant="secondary" text={t('report.copyright.note')} />
                        <Radio.Group
                            label={t('report.copyright.role')}
                            value={role}
                            onValueChange={(value) => setRole(value as ClaimantRole)}
                        >
                            <Radio value="rights_holder" label={t('report.copyright.holder')} />
                            <Radio value="representative" label={t('report.copyright.representative')} />
                        </Radio.Group>
                        <Input
                            label={t('report.copyright.rightsHolder')}
                            descriptionTrailing={t('report.copyright.rightsHolderDescription')}
                            required
                            value={rightsHolder}
                            maxLength={254}
                            autoComplete="organization"
                            onValueChange={setRightsHolder}
                        />
                        <Textarea
                            label={t('report.copyright.work')}
                            description={t('report.copyright.workDescription')}
                            required
                            value={work}
                            maxLength={2000}
                            onValueChange={setWork}
                        />
                    </FormSection>
                )}
                <FormSection title={t('report.sections.contact')}>
                    <Input
                        label={t('common.email')}
                        badge={copyright ? undefined : t('common.optional')}
                        descriptionTrailing={
                            copyright ? t('report.copyright.emailDescription') : t('report.emailDescription')
                        }
                        type="email"
                        required={copyright}
                        value={email}
                        autoComplete="email"
                        onValueChange={setEmail}
                    />
                    {copyright && (
                        <Checkbox
                            label={t('report.copyright.declaration')}
                            checked={declared}
                            onCheckedChange={(checked) => setDeclared(checked)}
                        />
                    )}
                </FormSection>
                <Text size="sm">{t('report.privacy')}</Text>
                {state.step === 'writing' && state.error && <ErrorMessage>{state.error}</ErrorMessage>}
                <Button type="submit" variant="primary" icon={FlagIcon} loading={state.step === 'sending'}>
                    {t('report.send')}
                </Button>
            </form>
        </Layout>
    );
}
