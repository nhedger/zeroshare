import { Heading, Text } from '@fluxui-dev/react';
import {
    ArrowDownTrayIcon,
    ClockIcon,
    CommandLineIcon,
    FolderIcon,
    KeyIcon,
    LockClosedIcon,
} from '@fluxui-dev/react/icons';
import { useTranslation } from 'react-i18next';
import { formatDuration, formatSize } from '../format';

export function Features({ maxSize, maxExpiry }: { maxSize: number; maxExpiry: number }) {
    const { t } = useTranslation();
    const features = [
        {
            icon: LockClosedIcon,
            title: t('features.encrypted.title'),
            text: t('features.encrypted.text'),
        },
        {
            icon: FolderIcon,
            title: t('features.folders.title'),
            text: t('features.folders.text', { size: formatSize(maxSize) }),
        },
        {
            icon: ClockIcon,
            title: t('features.expiry.title'),
            text: t('features.expiry.text', { duration: formatDuration(maxExpiry) }),
        },
        {
            icon: ArrowDownTrayIcon,
            title: t('features.downloadLimits.title'),
            text: t('features.downloadLimits.text'),
        },
        {
            icon: KeyIcon,
            title: t('features.passphrase.title'),
            text: t('features.passphrase.text'),
        },
        {
            icon: CommandLineIcon,
            title: t('features.terminal.title'),
            text: t('features.terminal.text'),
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
