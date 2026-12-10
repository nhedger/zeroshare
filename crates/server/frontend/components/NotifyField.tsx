import { Input, Switch } from '@fluxui-dev/react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useShared } from '../lib/shared';

/**
 * Where to email someone about what happens to a share or dropbox. Guests type an address. A signed-in
 * account turns emails on with a switch, which fills in its own address; they may change it, but
 * another address needs confirming first.
 */
export function NotifyField({
    label,
    description,
    accountDescription,
    value,
    onValueChange,
}: {
    /** What the email is about, such as "Email me when it's downloaded". */
    label: string;
    description: string;
    accountDescription: string;
    value: string;
    onValueChange: (email: string) => void;
}) {
    const { t } = useTranslation();
    const { user } = useShared();
    const [on, setOn] = useState(value !== '');

    if (!user) {
        return (
            <Input
                label={label}
                badge={t('common.optional')}
                descriptionTrailing={description}
                type="email"
                value={value}
                autoComplete="email"
                onValueChange={onValueChange}
            />
        );
    }

    return (
        <div className="space-y-4">
            <Switch
                label={label}
                description={accountDescription}
                checked={on}
                onCheckedChange={(checked) => {
                    setOn(checked);
                    onValueChange(checked ? user.email : '');
                }}
            />
            {on && (
                <Input
                    label={t('common.email')}
                    type="email"
                    required
                    value={value}
                    autoComplete="email"
                    onValueChange={onValueChange}
                />
            )}
        </div>
    );
}
