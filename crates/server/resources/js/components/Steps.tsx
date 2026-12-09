import { Text } from '@fluxui-dev/react';
import type { ReactNode } from 'react';

/** Numbered steps joined by a line, for instructions to follow in order. */
export function Steps({ children }: { children: ReactNode }) {
    return <ol className="[counter-reset:step]">{children}</ol>;
}

export function Step({ title, children }: { title: string; children?: ReactNode }) {
    return (
        <li className="group flex gap-3 [counter-increment:step]">
            <div aria-hidden className="flex flex-col items-center">
                <span className="flex size-6 shrink-0 items-center justify-center rounded-full bg-zinc-900 text-xs font-semibold text-white tabular-nums before:content-[counter(step)] dark:bg-white dark:text-zinc-900" />
                <span className="my-1.5 w-px flex-1 bg-zinc-200 group-last:hidden dark:bg-zinc-700" />
            </div>
            <div className="min-w-0 flex-1 pb-6 group-last:pb-0">
                <Text variant="strong" className="leading-6">
                    {title}
                </Text>
                {children}
            </div>
        </li>
    );
}
