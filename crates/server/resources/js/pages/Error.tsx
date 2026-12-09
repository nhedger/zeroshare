import { Head } from '@inertiajs/react';
import { Layout } from '../components/Layout';

export default function Error({ error }: { error: { status: number; message: string } }) {
    const missing = error.status === 404;

    return (
        <Layout
            title={missing ? 'There’s nothing here' : 'Something went wrong'}
            intro={missing ? 'Check the address, or start over from the home page.' : error.message}
        >
            <Head title={missing ? 'Not found' : 'Error'} />
        </Layout>
    );
}
