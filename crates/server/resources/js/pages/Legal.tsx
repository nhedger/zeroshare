import { Head } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { Layout } from '../components/Layout';

interface Props {
    page: 'privacy' | 'terms';
    /** The language it's written in: French, which is authoritative, or else English. */
    lang: 'fr' | 'en';
    /** Rendered by the server from the Markdown it ships with. */
    html: string;
}

/** The privacy policy or the terms of use. */
export default function Legal({ page, lang, html }: Props) {
    const { t } = useTranslation();
    const title = t(`legal.${page}`);

    return (
        <Layout title={title}>
            <Head title={title} />
            <div className="legal" lang={lang} dangerouslySetInnerHTML={{ __html: html }} />
        </Layout>
    );
}
