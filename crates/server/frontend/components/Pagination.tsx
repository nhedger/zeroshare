import { Button } from '@fluxui-dev/react';
import { ChevronLeftIcon, ChevronRightIcon } from '@fluxui-dev/react/icons';
import { useTranslation } from 'react-i18next';
import { formatNumber } from '../lib/format';

export interface Paginator {
    from: number | null;
    to: number | null;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
}

/** The page's place in a list and links to its neighbours, since Flux's own pagination is only in English. */
export function Pagination({ paginator }: { paginator: Paginator }) {
    const { t } = useTranslation();
    const { from, to, total, prev_page_url: previous, next_page_url: next } = paginator;

    if (total === 0) {
        return null;
    }

    return (
        <nav
            aria-label={t('pagination.label')}
            className="flex items-center justify-between gap-3 border-t border-zinc-100 pt-3 dark:border-zinc-700"
        >
            <span className="text-xs font-medium text-zinc-500 tabular-nums dark:text-zinc-400">
                {from !== null &&
                    to !== null &&
                    t('pagination.showing', {
                        from: formatNumber(from),
                        to: formatNumber(to),
                        total: formatNumber(total),
                    })}
            </span>
            <div className={previous || next ? 'flex gap-1' : 'hidden'}>
                <Button
                    size="sm"
                    variant="ghost"
                    icon={ChevronLeftIcon}
                    href={previous ?? undefined}
                    disabled={!previous}
                    aria-label={t('pagination.previous')}
                />
                <Button
                    size="sm"
                    variant="ghost"
                    icon={ChevronRightIcon}
                    href={next ?? undefined}
                    disabled={!next}
                    aria-label={t('pagination.next')}
                />
            </div>
        </nav>
    );
}
