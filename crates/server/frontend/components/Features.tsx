import { Heading, Link, Text } from '@fluxui-dev/react';
import { BellIcon, ClockIcon, CodeBracketIcon, FolderIcon, LockClosedIcon } from '@fluxui-dev/react/icons';
import type { ReactNode } from 'react';
import { Trans, useTranslation } from 'react-i18next';
import { formatDuration, formatSize } from '../lib/format';

/** Where zeroshare's code is published. */
const SOURCE_CODE = 'https://github.com/nhedger/zeroshare';

export function Features({ maxSize, maxExpiry }: { maxSize: number; maxExpiry: number }) {
    const { t } = useTranslation();
    const features: { icon: typeof LockClosedIcon; title: string; text: ReactNode }[] = [
        {
            icon: LockClosedIcon,
            title: t('features.encrypted.title'),
            text: t('features.encrypted.text'),
        },
        {
            icon: FolderIcon,
            title: t('features.folders.title', { size: formatSize(maxSize) }),
            text: t('features.folders.text'),
        },
        {
            icon: ClockIcon,
            title: t('features.expiry.title'),
            text: t('features.expiry.text', { duration: formatDuration(maxExpiry) }),
        },
        {
            icon: BellIcon,
            title: t('features.notify.title'),
            text: t('features.notify.text'),
        },
        {
            icon: CodeBracketIcon,
            title: t('features.open.title'),
            // Not `<link>`: i18next takes it for HTML's empty element and leaves the words outside.
            text: (
                <Trans
                    i18nKey="features.open.text"
                    components={{ repo: <Link href={SOURCE_CODE} target="_blank" rel="noopener noreferrer" /> }}
                />
            ),
        },
    ];

    return (
        <section aria-labelledby="features" className="pt-10 sm:pt-14">
            <Heading id="features" level={2} size="lg">
                {t('features.heading')}
            </Heading>
            <ul className="mt-6 grid gap-x-10 gap-y-8 sm:grid-cols-2">
                {features.map(({ icon: Icon, title, text }) => (
                    <li key={title} className="flex gap-3">
                        <Icon variant="outline" className="mt-px size-5 shrink-0 text-accent-content" />
                        <div>
                            <Heading level={3}>{title}</Heading>
                            <Text className="mt-1">{text}</Text>
                        </div>
                    </li>
                ))}
            </ul>
        </section>
    );
}
