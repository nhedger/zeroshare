import { Button, Text } from '@fluxui-dev/react';
import { useTranslation } from 'react-i18next';
import { useShared } from '../lib/shared';
import { localize } from '../i18n';

/** Shown in place of a form that this server only lets accounts use, in the drop zone's shape. */
export function SignInPrompt({ action }: { action: 'send' | 'createDropbox' }) {
    const { t } = useTranslation();
    const { accounts, user } = useShared();

    return (
        <div className="flex flex-col items-center gap-4 rounded-xl border-2 border-dashed border-zinc-200 px-6 py-16 text-center dark:border-white/15">
            {user ? (
                <Text className="max-w-sm">
                    {action === 'send' ? t('signInPrompt.send.cantYet') : t('signInPrompt.createDropbox.cantYet')}
                </Text>
            ) : (
                <>
                    <Text className="max-w-sm">
                        {action === 'send' ? t('signInPrompt.send.signIn') : t('signInPrompt.createDropbox.signIn')}
                    </Text>
                    {accounts && (
                        <Button href={localize('/login')} variant="primary">
                            {t('common.signIn')}
                        </Button>
                    )}
                </>
            )}
        </div>
    );
}
