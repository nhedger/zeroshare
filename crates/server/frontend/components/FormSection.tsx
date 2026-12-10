import { Heading } from '@fluxui-dev/react';
import { type ReactNode, useId } from 'react';

/** A titled group of fields, with a line above all but the first. */
export function FormSection({ title, children }: { title: string; children: ReactNode }) {
    const id = useId();

    return (
        <section
            aria-labelledby={id}
            className="space-y-5 border-zinc-800/10 not-first-of-type:border-t not-first-of-type:pt-8 dark:border-white/10"
        >
            <Heading id={id} level={2} size="lg">
                {title}
            </Heading>
            {children}
        </section>
    );
}
