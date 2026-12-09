import { Heading, Text } from '@fluxui-dev/react';
import {
    ArrowDownTrayIcon,
    ClockIcon,
    CommandLineIcon,
    FolderIcon,
    KeyIcon,
    LockClosedIcon,
} from '@fluxui-dev/react/icons';
import { formatDuration, formatLimit } from '../format';

export function Features({ maxSize, maxExpiry }: { maxSize: number; maxExpiry: number }) {
    const features = [
        {
            icon: LockClosedIcon,
            title: 'End-to-end encrypted',
            text: 'File names and contents are encrypted on your device. Only the link can decrypt them.',
        },
        {
            icon: FolderIcon,
            title: 'Whole folders, large files',
            text: `Send up to ${formatLimit(maxSize)} at a time. Folders keep their structure.`,
        },
        {
            icon: ClockIcon,
            title: 'Gone when you want',
            text: `Files expire after ${formatDuration(maxExpiry)} at most. You can also delete them early with a private link.`,
        },
        {
            icon: ArrowDownTrayIcon,
            title: 'Download limits',
            text: 'Stop the link from working after one download, or after as many as you choose.',
        },
        {
            icon: KeyIcon,
            title: 'Optional passphrase',
            text: 'Add a second lock, so that a leaked link isn’t enough to open your files.',
        },
        {
            icon: CommandLineIcon,
            title: 'Works in the terminal',
            text: 'Send and receive with the zeroshare command. Its links open here, and the other way around.',
        },
    ];

    return (
        <section aria-labelledby="features" className="pt-10 sm:pt-14">
            <Heading id="features" level={2} size="lg">
                What you get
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
