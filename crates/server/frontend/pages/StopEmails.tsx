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

/** The link at the foot of a notification email lands here, so that mail scanners opening it don't stop the emails. */
export default function StopEmails({ email, kind, action }: Props) {
    const { t } = useTranslation();

    return (
        <Layout
            narrow
            bare
            title={t('stopEmails.title')}
            intro={t(kind === 'shares' ? 'stopEmails.introShares' : 'stopEmails.introDropboxes', { email })}
        >
            <Head title={t('stopEmails.title')} />
            <Form action={action} method="post">
                <Button type="submit" variant="danger" className="w-full" autoFocus>
                    {t('stopEmails.submit')}
                </Button>
            </Form>
        </Layout>
    );
}
