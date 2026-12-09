import { Button, Callout, Input, Text } from '@fluxui-dev/react';
import { Form, Head, usePage } from '@inertiajs/react';
import { useTranslation } from 'react-i18next';
import { Layout } from '../components/Layout';

interface Props {
    /** The code from the link that `zs login` opened, if any. */
    code: string;
    /** What the waiting client calls itself, when the code is waiting. */
    name: string | null;
    minutes: number;
}

/** Approves `zs login`, which turns the token it holds into one of this account's API tokens. */
export default function CliLogin({ code, name, minutes }: Props) {
    const { t } = useTranslation();
    const { approved } = usePage().flash;

    if (approved === true) {
        return (
            <Layout narrow title={t('cliLogin.doneTitle')} intro={t('cliLogin.doneIntro')}>
                <Head title={t('cliLogin.doneTitle')} />
            </Layout>
        );
    }

    return (
        <Layout narrow title={t('cliLogin.title')} intro={t('cliLogin.intro')}>
            <Head title={t('cliLogin.title')} />
            {code !== '' && name === null && <Callout variant="warning">{t('cliLogin.notWaiting')}</Callout>}
            <Form action="/cli/login" method="post" className="space-y-6">
                <Input
                    name="code"
                    label={t('cliLogin.code')}
                    description={name === null ? undefined : t('cliLogin.device', { name })}
                    defaultValue={code}
                    placeholder="XXXX-XXXX"
                    autoComplete="off"
                    autoCapitalize="characters"
                    spellCheck={false}
                    inputClassName="text-center font-mono text-xl tracking-widest uppercase"
                    autoFocus={code === ''}
                />
                <Button type="submit" variant="primary" className="w-full" autoFocus={code !== ''}>
                    {t('cliLogin.approve')}
                </Button>
            </Form>
            <Text size="sm" className="text-center">
                {t('cliLogin.warning', { count: minutes })}
            </Text>
        </Layout>
    );
}
