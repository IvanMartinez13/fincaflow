import { Link } from '@inertiajs/react';
import { IconChevronLeft, IconChevronRight, IconLoader2 } from '@tabler/icons-react';
import type { ComponentProps, ReactNode } from 'react';

const tones = {
    neutral: 'bg-canvas text-ink border-line',
    success: 'bg-success-soft text-success-ink border-success/25',
    warning: 'bg-warning-soft text-warning-ink border-warning/25',
    danger: 'bg-danger-soft text-danger-ink border-danger/25',
    info: 'bg-info-soft text-info-ink border-info/25',
};

type Tone = keyof typeof tones;

export function Button({
    variant = 'primary',
    busy = false,
    className = '',
    children,
    disabled,
    ...props
}: ComponentProps<'button'> & { variant?: 'primary' | 'outline' | 'danger'; busy?: boolean }) {
    return (
        <button
            type="button"
            {...props}
            className={'ui-button ui-button-' + variant + ' ' + className}
            disabled={disabled || busy}
            aria-busy={busy}
        >
            {busy && <IconLoader2 aria-hidden className="size-4 motion-safe:animate-spin" />}
            {children}
        </button>
    );
}

export function Field({
    id,
    label,
    error,
    children,
}: {
    id: string;
    label: string;
    error?: string;
    children: ReactNode;
}) {
    return (
        <div className="grid gap-2">
            <label htmlFor={id} className="text-sm font-semibold">
                {label}
            </label>
            {children}
            {error && (
                <p id={id + '-error'} className="text-sm text-danger-ink" role="alert">
                    {error}
                </p>
            )}
        </div>
    );
}

export function Select(props: ComponentProps<'select'>) {
    return <select {...props} className={'ui-field ' + (props.className ?? '')} />;
}

export function Card({ className = '', ...props }: ComponentProps<'section'>) {
    return <section data-slot="card" {...props} className={'rounded-xl border border-line bg-surface ' + className} />;
}

export function Badge({ tone = 'neutral', children }: { tone?: Tone; children: ReactNode }) {
    return (
        <span
            className={
                'inline-flex items-center gap-1.5 rounded-md border px-2 py-0.5 text-xs font-medium ' + tones[tone]
            }
        >
            {children}
        </span>
    );
}

export function Alert({ tone = 'info', children }: { tone?: Tone; children: ReactNode }) {
    return (
        <div
            role={tone === 'danger' ? 'alert' : 'status'}
            className={'rounded-lg border px-4 py-3 text-sm ' + tones[tone]}
        >
            {children}
        </div>
    );
}

export function PageHeader({
    title,
    description,
    actions,
}: {
    title: string;
    description?: string;
    actions?: ReactNode;
}) {
    return (
        <header className="mb-6 flex flex-wrap items-end justify-between gap-4">
            <div className="min-w-0">
                <h1 className="text-2xl font-semibold tracking-tight sm:text-[1.75rem]">{title}</h1>
                {description && <p className="mt-1.5 text-sm wrap-break-word text-muted">{description}</p>}
            </div>
            {actions}
        </header>
    );
}

export function EmptyState({
    icon,
    title,
    description,
    action,
}: {
    icon: ReactNode;
    title: string;
    description: string;
    action?: ReactNode;
}) {
    return (
        <Card className="grid justify-items-center px-6 py-12 text-center sm:py-18">
            <div className="mb-4 grid size-12 place-items-center rounded-xl bg-primary-soft text-secondary">{icon}</div>
            <h2 className="text-lg font-semibold">{title}</h2>
            <p className="mt-2 max-w-sm text-sm leading-6 text-muted">{description}</p>
            {action && <div className="mt-5">{action}</div>}
        </Card>
    );
}

export function Skeleton({ className = '' }: { className?: string }) {
    return (
        <div
            data-slot="skeleton"
            aria-hidden="true"
            className={'rounded-md bg-line motion-safe:animate-pulse ' + className}
        />
    );
}

export function Table({ children, ...props }: ComponentProps<'table'>) {
    return (
        <div data-slot="table-container" className="overflow-x-auto">
            <table
                data-slot="table"
                {...props}
                className="w-full text-left text-sm [&_td]:px-4 [&_td]:py-3.5 [&_th]:px-4 [&_th]:py-3.5 sm:[&_td]:px-5 sm:[&_th]:px-5"
            >
                {children}
            </table>
        </div>
    );
}

export function Pagination({ previous, next }: { previous: string | null; next: string | null }) {
    if (!previous && !next) return null;
    return (
        <nav aria-label="Paginación" className="flex flex-wrap justify-end gap-2 border-t border-line p-4">
            {previous && (
                <Link href={previous} className="ui-button ui-button-outline">
                    <IconChevronLeft aria-hidden className="size-4" />
                    Anterior
                </Link>
            )}
            {next && (
                <Link href={next} className="ui-button ui-button-outline">
                    Siguiente
                    <IconChevronRight aria-hidden className="size-4" />
                </Link>
            )}
        </nav>
    );
}

export function Breadcrumbs({ items }: { items: { label: string; href?: string }[] }) {
    return (
        <nav aria-label="Ruta de navegación" className="min-w-0 flex-1 text-sm">
            <ol className="flex min-w-0 items-center gap-2">
                {items.map(({ label, href }, index) => (
                    <li
                        key={label}
                        aria-current={href ? undefined : 'page'}
                        className={href ? 'hidden shrink-0 items-center gap-2 sm:flex' : 'min-w-0 truncate font-medium'}
                    >
                        {href ? (
                            <>
                                <Link href={href} className="text-muted hover:text-ink">
                                    {label}
                                </Link>
                                <IconChevronRight aria-hidden="true" className="size-4 text-muted" />
                            </>
                        ) : (
                            label
                        )}
                        <span className="sr-only">{index < items.length - 1 ? ' / ' : ''}</span>
                    </li>
                ))}
            </ol>
        </nav>
    );
}
