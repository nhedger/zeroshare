import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';

/** Floats a "Last used" pill on the corner of the button for the way this browser last signed in. */
export function LastUsed({ shown, children }: { shown: boolean; children: ReactNode }) {
    const { t } = useTranslation();
    if (!shown) {
        return children;
    }

    return (
        // A grid, so the button fills the wrapper exactly as it would its own cell.
        <div className="relative grid">
            {children}
            <span className="pointer-events-none absolute -top-2 -right-1.5 rounded-full bg-(--color-accent) px-1.5 text-[10px] leading-4 font-medium whitespace-nowrap text-(--color-accent-foreground) ring-2 ring-white dark:ring-zinc-800">
                {t('auth.login.lastUsed')}
            </span>
        </div>
    );
}
