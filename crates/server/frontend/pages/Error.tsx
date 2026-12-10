import { Head } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { Layout } from '../components/Layout';

export default function Error({ error }: { error: { status: number; message: string } }) {
    const { t } = useTranslation();
    const missing = error.status === 404;

    return (
        <Layout
            title={missing ? t('error.notFoundTitle') : t('error.title')}
            intro={missing ? t('error.notFoundIntro') : error.message}
        >
            <Head title={missing ? t('error.notFoundHeadTitle') : t('error.headTitle')} />
        </Layout>
    );
}
