import { Button, Link, Otp, Text } from '@fluxui-dev/react';
import { Form, Head } from '@inertiajs/react';
import { Trans, useTranslation } from 'react-i18next';
import { Layout } from '../../components/Layout';
import { localize } from '../../i18n';

export default function CheckEmail({ email, minutes }: { email: string; minutes: number }) {
    const { t } = useTranslation();

    return (
        <Layout narrow bare title={t('auth.checkEmail.title')} intro={t('auth.checkEmail.intro', { email })}>
            <Head title={t('auth.checkEmail.title')} />
            <Form action="/login/code" method="post" className="space-y-6" resetOnError>
                <Otp
                    name="code"
                    aria-label={t('auth.checkEmail.code')}
                    length={6}
                    mode="numeric"
                    submit="auto"
                    autoFocus
                    className="mx-auto w-fit"
                />
                <Button type="submit" variant="primary" className="w-full">
                    {t('common.signIn')}
                </Button>
            </Form>
            <Text className="text-center">
                <Trans
                    i18nKey="auth.checkEmail.expiry"
                    count={minutes}
                    components={{ to: <Link href={localize('/login')} /> }}
                />
            </Text>
        </Layout>
    );
}
