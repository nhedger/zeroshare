import { Brand, Heading, Text } from '@fluxui-dev/react';
import { LockClosedIcon } from '@fluxui-dev/react/icons';
import type { ReactNode } from 'react';

export function Layout({ title, intro, children }: { title: string; intro?: ReactNode; children?: ReactNode }) {
    return (
        <div className="mx-auto flex min-h-dvh max-w-2xl flex-col px-5 py-6 sm:py-10">
            <header className="flex">
                <Brand
                    name="zeroshare"
                    logo={<LockClosedIcon variant="micro" />}
                    logoClassName="bg-accent text-accent-foreground"
                />
            </header>
            <main className="flex-1 py-10 sm:py-16">
                <Heading level={1} size="2xl" className="text-balance">
                    {title}
                </Heading>
                {intro && (
                    <Text size="lg" className="mt-2 max-w-prose wrap-anywhere">
                        {intro}
                    </Text>
                )}
                <div className="mt-8 space-y-6">{children}</div>
            </main>
        </div>
    );
}
