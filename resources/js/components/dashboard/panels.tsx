import { Link } from '@inertiajs/react';
import { IconActivity, IconArrowRight, IconArrowUpRight, type Icon } from '@tabler/icons-react';
import type { ReactNode } from 'react';
import { Card } from '../ui/primitives';
import { activityDate, count } from './charts';

type Metric = { label: string; value: number; context: string; href: string; icon: Icon; accent?: boolean };

export function MetricStrip({ metrics }: { metrics: Metric[] }) {
    return (
        <Card
            aria-label="Indicadores actuales"
            className={
                'grid grid-cols-2 gap-px overflow-hidden bg-line! ' +
                (metrics.length === 5 ? 'sm:grid-cols-3 xl:grid-cols-5' : 'sm:grid-cols-4')
            }
        >
            {metrics.map(({ label, value, context, href, icon: Symbol, accent }, index) => (
                <Link
                    key={label}
                    href={href}
                    className={
                        'group relative flex min-w-0 flex-col gap-2 bg-surface px-3 py-3 outline-offset-[-3px] hover:bg-primary-soft/50 sm:px-4 sm:py-4 ' +
                        (metrics.length === 5 && index === 4 ? 'col-span-2 xl:col-span-1' : '')
                    }
                >
                    <span className="flex items-start justify-between gap-1">
                        <span
                            className={
                                'grid size-8 shrink-0 place-items-center rounded-lg ' +
                                (accent ? 'bg-warning-soft text-warning-ink' : 'bg-primary-soft text-secondary')
                            }
                        >
                            <Symbol aria-hidden className="size-4" />
                        </span>
                        <IconArrowUpRight aria-hidden className="size-4 text-muted group-hover:text-secondary" />
                    </span>
                    <span className="flex flex-col gap-0.5">
                        <span className="text-xs leading-4 font-medium sm:text-sm">{label}</span>
                        <strong className="text-2xl leading-tight font-semibold tracking-tight tabular-nums sm:text-[1.7rem]">
                            {count(value)}
                        </strong>
                        <span className="text-xs leading-4 text-muted">{context}</span>
                    </span>
                </Link>
            ))}
        </Card>
    );
}

type ActivityItem = {
    id: string;
    label: string;
    href: string;
    title: string;
    at: string;
    dateOnly?: boolean;
    detail?: string | null;
    context?: string;
};

export function ActivityFeed({ items, description }: { items: ActivityItem[]; description?: string }) {
    return (
        <Card className="min-w-0 overflow-hidden">
            <div className="flex items-center gap-2 border-b border-line px-4 py-4 sm:px-5">
                <IconActivity aria-hidden className="size-5 shrink-0 text-secondary" />
                <div>
                    <h2 className="font-semibold tracking-tight">Actividad reciente</h2>
                    {description && <p className="mt-1 text-xs text-muted">{description}</p>}
                </div>
            </div>
            {items.length ? (
                <>
                    <ActivityItems items={items.slice(0, 4)} />
                    {items.length > 4 && (
                        <details className="border-t border-line">
                            <summary className="cursor-pointer rounded-sm px-4 py-3 text-xs font-semibold text-secondary sm:px-5">
                                Ver más actividad
                            </summary>
                            <ActivityItems items={items.slice(4)} start={5} />
                        </details>
                    )}
                </>
            ) : (
                <p className="px-5 py-5 text-sm text-muted">No hay actividad registrada.</p>
            )}
        </Card>
    );
}

function ActivityItems({ items, start = 1 }: { items: ActivityItem[]; start?: number }) {
    return (
        <ol start={start} className="divide-y divide-line">
            {items.map(({ id, label, href, title, detail, context, at, dateOnly }) => (
                <li key={id}>
                    <Link
                        href={href}
                        className="group flex min-w-0 items-start gap-3 px-4 py-3 outline-offset-[-3px] hover:bg-primary-soft/45 sm:px-5"
                    >
                        <span className="mt-1.5 size-2 shrink-0 rounded-full bg-primary" aria-hidden />
                        <div className="min-w-0 flex-1">
                            <p className="text-xs font-semibold text-secondary">{label}</p>
                            <p className="mt-0.5 text-sm font-medium wrap-anywhere">{title}</p>
                            {detail && <p className="mt-0.5 line-clamp-2 text-xs wrap-anywhere text-muted">{detail}</p>}
                            {context && <p className="mt-1 text-xs wrap-anywhere text-muted">{context}</p>}
                            <time dateTime={at} className="mt-0.5 block text-xs text-muted">
                                {activityDate(at, dateOnly)}
                            </time>
                        </div>
                        <IconArrowRight
                            aria-hidden
                            className="mt-1 size-4 shrink-0 text-muted group-hover:text-secondary"
                        />
                    </Link>
                </li>
            ))}
        </ol>
    );
}

export function PanelLink({ href, children }: { href: string; children: ReactNode }) {
    return (
        <Link
            href={href}
            className="inline-flex min-h-8 items-center gap-1.5 rounded px-1 text-xs font-semibold text-secondary hover:underline"
        >
            {children}
            <IconArrowRight aria-hidden className="size-3.5" />
        </Link>
    );
}
