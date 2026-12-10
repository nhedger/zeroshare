import { Callout } from '@fluxui-dev/react';
import { ExclamationTriangleIcon } from '@fluxui-dev/react/icons';
import type { ReactNode } from 'react';

export function ErrorMessage({ children }: { children: ReactNode }) {
    return <Callout role="alert" variant="danger" icon={ExclamationTriangleIcon} text={children} />;
}
