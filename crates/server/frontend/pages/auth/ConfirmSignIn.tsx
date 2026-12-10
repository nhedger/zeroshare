import { Button } from '@fluxui-dev/react';
import { Form, Head } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { Layout } from '../../components/Layout';
import { useShared } from '../../lib/shared';

/** A sign-in link lands here, so that mail scanners opening the link don't use it up. */
export default function ConfirmSignIn({ token, email }: { token: string; email: string }) {
    const { t } = useTranslation();
    const { brand } = useShared();

    return (
        <Layout
            narrow
            bare
            title={t('auth.confirm.title', { name: brand?.name ?? 'zeroshare' })}
            intro={t('auth.confirm.intro', { email })}
        >
            <Head title={t('common.signIn')} />
            <Form action={`/login/link/${token}`} method="post">
                <Button type="submit" variant="primary" className="w-full" autoFocus>
                    {t('common.signIn')}
                </Button>
            </Form>
        </Layout>
    );
}
