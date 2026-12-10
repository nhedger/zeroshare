import { Badge, Link, Text } from '@fluxui-dev/react';
import { XMarkIcon } from '@fluxui-dev/react/icons';

/** A filter a list is narrowed by, with a link to the list without it. */
export function FilterChip({
    label,
    value,
    clearLabel,
    clearHref,
    mono,
}: {
    label: string;
    value?: string;
    clearLabel: string;
    clearHref: string;
    mono?: boolean;
}) {
    return (
        <div className="flex items-center gap-2">
            {value !== undefined && <Text size="sm">{label}</Text>}
            <Badge size="sm" className={mono ? 'font-mono' : undefined}>
                {value ?? label}
                <Link href={clearHref} aria-label={clearLabel} className="ms-1 inline-flex">
                    <XMarkIcon variant="micro" className="size-3.5" />
                </Link>
            </Badge>
        </div>
    );
}
