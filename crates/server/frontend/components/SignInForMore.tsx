import { Link, Text } from '@fluxui-dev/react';
import { Trans } from 'react-i18next';
import { formatDuration, formatSize } from '../lib/format';
import type { Limits } from '../lib/shared';
import { localize } from '../i18n';

/** Tells a guest what signing in would raise: the largest share, the longest lifetime, or both. */
export function SignInForMore({
    limits,
    accountLimits,
    only,
}: {
    limits: Limits;
    accountLimits: Limits;
    only?: 'size' | 'expiry';
}) {
    const size = only !== 'expiry' && accountLimits.maxSize > limits.maxSize;
    const expiry = only !== 'size' && accountLimits.maxExpiry > limits.maxExpiry;
    if (!size && !expiry) {
        return null;
    }
    const key = size && expiry ? 'limits.signInForBoth' : size ? 'limits.signInForSize' : 'limits.signInForExpiry';

    return (
        <Text>
            <Trans
                i18nKey={key}
                values={{ size: formatSize(accountLimits.maxSize), duration: formatDuration(accountLimits.maxExpiry) }}
                components={{ in: <Link href={localize('/login')} /> }}
            />
        </Text>
    );
}
