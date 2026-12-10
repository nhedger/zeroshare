import { Button } from '@fluxui-dev/react';
import { Form, Head } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { Layout } from '../components/Layout';

interface Props {
    email: string;
    kind: 'shares' | 'dropboxes';
    /** The signed link this page was opened with, which the button posts back to. */
    action: string;
}

/** A confirmation link lands here, so that mail scanners opening the link don't confirm it. */
export default function ConfirmEmail({ email, kind, action }: Props) {
    const { t } = useTranslation();

    return (
        <Layout
            narrow
            bare
            title={t('confirmEmail.title')}
            intro={t(kind === 'shares' ? 'confirmEmail.introShares' : 'confirmEmail.introDropboxes', { email })}
        >
            <Head title={t('confirmEmail.title')} />
            <Form action={action} method="post">
                <Button type="submit" variant="primary" className="w-full" autoFocus>
                    {t('confirmEmail.submit')}
                </Button>
            </Form>
        </Layout>
    );
}
