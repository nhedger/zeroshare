import { Button, Input } from '@fluxui-dev/react';
import { EnvelopeIcon } from '@fluxui-dev/react/icons';
import { Form, Head } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { LastUsed } from '../../components/LastUsed';
import { Layout } from '../../components/Layout';
import { SignInProviders } from '../../components/SignInProviders';
import type { SignInProvider } from '../../shared';

interface Props {
    emailLinks: boolean;
    providers: SignInProvider[];
    /** How this browser last signed in: `email`, or a provider's ID. */
    lastUsed: string | null;
}

export default function Login({ emailLinks, providers, lastUsed }: Props) {
    const { t } = useTranslation();

    return (
        <Layout narrow bare title={t('auth.login.title')}>
            <Head title={t('common.signIn')} />
            {emailLinks && (
                <Form action="/login" method="post" className="space-y-6">
                    <Input
                        aria-label={t('common.email')}
                        placeholder={t('common.email')}
                        name="email"
                        type="email"
                        autoComplete="email"
                        descriptionTrailing={t('auth.login.emailDescription')}
                        required
                        autoFocus
                    />
                    <LastUsed shown={lastUsed === 'email'}>
                        <Button type="submit" variant="primary" icon={EnvelopeIcon} className="w-full">
                            {t('auth.login.submit')}
                        </Button>
                    </LastUsed>
                </Form>
            )}
            <SignInProviders providers={providers} separated={emailLinks} lastUsed={lastUsed} />
        </Layout>
    );
}
