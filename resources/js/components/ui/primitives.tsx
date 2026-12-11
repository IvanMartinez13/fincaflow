import { Link } from '@inertiajs/react';
import {
    IconAlertCircle,
    IconChevronLeft,
    IconChevronRight,
    IconCircleCheck,
    IconInfoCircle,
    IconLoader2,
} from '@tabler/icons-react';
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
        <div className="grid min-w-0 gap-1.5">
            <label htmlFor={id} className="text-sm font-medium">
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
    return (
        <section
            data-slot="card"
            {...props}
            className={'rounded-xl border border-line bg-surface shadow-xs ' + className}
        />
    );
}

export function Badge({ tone = 'neutral', children }: { tone?: Tone; children: ReactNode }) {
    return (
        <span
            data-slot="badge"
            className={
                'inline-flex items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-xs leading-5 font-medium ' +
                tones[tone]
            }
        >
            {children}
        </span>
    );
}

export function Alert({ tone = 'info', children }: { tone?: Tone; children: ReactNode }) {
    const Icon =
        tone === 'danger' || tone === 'warning'
            ? IconAlertCircle
            : tone === 'success'
              ? IconCircleCheck
              : IconInfoCircle;
    return (
        <div
            role={tone === 'danger' ? 'alert' : 'status'}
            className={'flex items-start gap-2.5 rounded-lg border px-4 py-3 text-sm ' + tones[tone]}
        >
            <Icon aria-hidden className="mt-0.5 size-4 shrink-0" />
            <div className="min-w-0 wrap-anywhere">{children}</div>
        </div>
    );
}

export function PageHeader({
    level = 1,
    title,
    description,
    actions,
}: {
    level?: 1 | 2;
    title: string;
    description?: string;
    actions?: ReactNode;
}) {
    const Heading = level === 1 ? 'h1' : 'h2';
    return (
        <header className={'flex flex-wrap items-center justify-between gap-3 ' + (level === 1 ? 'mb-5' : 'mb-3')}>
            <div className="min-w-0">
                <Heading
                    className={
                        'font-semibold wrap-anywhere tracking-tight ' +
                        (level === 1 ? 'text-[1.65rem] leading-tight sm:text-[2rem]' : 'text-lg')
                    }
                >
                    {title}
                </Heading>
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
        <Card className="grid justify-items-center px-6 py-9 text-center sm:py-12">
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
            className={'rounded-md bg-line/75 motion-safe:animate-pulse ' + className}
        />
    );
}

export function Table({
    children,
    stacked = false,
    className = '',
    ...props
}: ComponentProps<'table'> & { stacked?: boolean }) {
    return (
        <div data-slot="table-container" className="overflow-x-auto">
            <table
                role="table"
                data-slot="table"
                {...props}
                className={`ui-table ${stacked ? 'ui-table-stacked' : ''} ${className}`}
            >
                {children}
            </table>
        </div>
    );
}

export function Pagination({ previous, next }: { previous: string | null; next: string | null }) {
    if (!previous && !next) return null;
    return (
        <nav aria-label="Paginación" className="flex flex-wrap justify-end gap-2 border-t border-line px-4 py-2.5">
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
                        className={
                            href ? 'hidden min-w-0 items-center gap-2 sm:flex' : 'min-w-0 truncate font-semibold'
                        }
                    >
                        {href ? (
                            <>
                                <Link href={href} className="truncate text-muted hover:text-ink">
                                    {label}
                                </Link>
                                <IconChevronRight aria-hidden="true" className="size-3.5 shrink-0 text-muted" />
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
