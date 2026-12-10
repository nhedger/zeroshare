import { Head } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { Layout } from '../components/Layout';

interface Props {
    page: 'privacy' | 'terms';
    /**
     * The language it's written in: the visitor's, or else English. Null for an operator's single
     * file, whose language the server doesn't know.
     */
    lang: string | null;
    /** Rendered by the server from zeroshare's Markdown or the operator's. */
    html: string;
}

/** The privacy policy or the terms of use. */
export default function Legal({ page, lang, html }: Props) {
    const { t } = useTranslation();
    const title = t(`legal.${page}`);

    return (
        <Layout title={title}>
            <Head title={title} />
            <div className="legal" lang={lang ?? undefined} dangerouslySetInnerHTML={{ __html: html }} />
        </Layout>
    );
}
