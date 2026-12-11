import { Form, Link, usePage } from '@inertiajs/react';
import { IconChevronDown, IconSearch } from '@tabler/icons-react';
import { useState, type ReactNode } from 'react';
import { ConfirmCancel, ConfirmDialog } from './overlays';
import { Alert, Badge, Button, Card, Field, Select } from './primitives';

export function StatusSummary({ items }: { items: { label: string; value: number | string }[] }) {
    return (
        <dl className="mb-4 grid grid-cols-2 gap-3 rounded-xl border border-line bg-surface p-3 sm:flex sm:items-center sm:gap-0 sm:divide-x sm:divide-line">
            {items.map(({ label, value }) => (
                <div key={label} className="flex items-center gap-2 px-2 sm:px-4">
                    <dt className="text-sm text-muted">{label}</dt>
                    <dd className="-order-1 text-lg font-semibold tracking-tight tabular-nums">{value}</dd>
                </div>
            ))}
        </dl>
    );
}

export function RecordStatus({ status, label }: { status: string; label?: string }) {
    const tone =
        status === 'active' || status === 'resolved' || status === 'current'
            ? 'success'
            : status === 'pending' || status === 'high'
              ? 'warning'
              : status === 'urgent'
                ? 'danger'
                : status === 'open' || status === 'in_progress' || status === 'future'
                  ? 'info'
                  : 'neutral';
    return (
        <Badge tone={tone}>
            <span className="size-1.5 shrink-0 rounded-full bg-current" aria-hidden />
            {label ?? ({ active: 'Activo', inactive: 'Inactivo', archived: 'Archivado' }[status] || status)}
        </Badge>
    );
}

export function ListFilters({
    action,
    query,
    placeholder = 'Buscar…',
    children,
}: {
    action: string;
    query?: string | null;
    placeholder?: string;
    children: ReactNode;
}) {
    const { url } = usePage();
    const [expanded, setExpanded] = useState<boolean | null>(null);
    const params = new URLSearchParams(url.split('?')[1] ?? '');
    const activeFilters = [...params.entries()].some(([name, value]) => name !== 'q' && name !== 'page' && value);
    const showFilters = expanded ?? activeFilters;
    return (
        <Card className="mb-4 px-4 py-3">
            <Form key={url} action={action} method="get" className="flex flex-wrap items-end gap-x-3 gap-y-2.5">
                {({ processing }) => (
                    <>
                        <div className="min-w-0 grow basis-full sm:basis-52">
                            <Field id="q" label="Buscar">
                                <div className="relative">
                                    <IconSearch
                                        aria-hidden
                                        className="pointer-events-none absolute top-3 left-3 size-4 text-muted"
                                    />
                                    <input
                                        id="q"
                                        name="q"
                                        type="search"
                                        defaultValue={query ?? ''}
                                        placeholder={placeholder}
                                        className="ui-field pl-9"
                                    />
                                </div>
                            </Field>
                        </div>
                        {children && (
                            <Button
                                type="button"
                                className="sm:hidden"
                                variant="outline"
                                aria-expanded={showFilters}
                                aria-controls="list-filter-options"
                                onClick={() => setExpanded(!showFilters)}
                            >
                                <IconChevronDown
                                    aria-hidden
                                    className={'size-4 ' + (showFilters ? 'rotate-180' : '')}
                                />
                                {showFilters ? 'Ocultar filtros' : 'Más filtros'}
                            </Button>
                        )}
                        {children && (
                            <div id="list-filter-options" className={showFilters ? 'contents' : 'hidden sm:contents'}>
                                {children}
                            </div>
                        )}
                        <div className="flex flex-wrap items-center gap-1">
                            <Button type="submit" variant="outline" busy={processing}>
                                Filtrar
                            </Button>
                            {url.includes('?') && (
                                <Link href={action} className="ui-button text-muted hover:bg-canvas">
                                    Limpiar
                                </Link>
                            )}
                        </div>
                    </>
                )}
            </Form>
        </Card>
    );
}

export function SectionLinks({ items }: { items: { id: string; label: string }[] }) {
    return (
        <nav aria-label="Secciones de la ficha" className="mb-5 flex flex-wrap gap-1 border-b border-line pb-2">
            {items.map(({ id, label }) => (
                <a
                    key={id}
                    href={'#' + id}
                    className="inline-flex min-h-9 items-center gap-1.5 rounded-lg px-2.5 text-sm font-medium text-secondary hover:bg-primary-soft"
                >
                    {label}
                </a>
            ))}
        </nav>
    );
}

export function FormSection({
    title,
    description,
    children,
}: {
    title: string;
    description?: string;
    children: ReactNode;
}) {
    return (
        <section className="ui-form-section">
            <div>
                <h2 className="font-semibold">{title}</h2>
                {description && <p className="mt-1 text-sm leading-5 text-muted">{description}</p>}
            </div>
            <div className="grid min-w-0 gap-4 sm:grid-cols-2">{children}</div>
        </section>
    );
}

export function FormActions({
    cancel,
    label = 'Guardar cambios',
    processing,
}: {
    cancel: string;
    label?: string;
    processing: boolean;
}) {
    return (
        <div className="ui-form-actions">
            <Link href={cancel} className="ui-button ui-button-outline">
                Cancelar
            </Link>
            <Button type="submit" busy={processing}>
                {label}
            </Button>
        </div>
    );
}

export function FormFeedback({ errors }: { errors: Record<string, string> }) {
    const messages = [...new Set(Object.values(errors).filter(Boolean))];
    if (!messages.length) return null;
    return (
        <div className="px-4 pt-4 sm:px-6">
            <Alert tone="danger">
                <p className="font-semibold">Revisa los datos del formulario.</p>
                <ul className="mt-1 list-disc pl-5">
                    {messages.map((message) => (
                        <li key={message}>{message}</li>
                    ))}
                </ul>
            </Alert>
        </div>
    );
}

export function ConfirmedStatus({
    action,
    current,
    options,
}: {
    action: string;
    current: string;
    options: ReadonlyArray<readonly [string, string]>;
}) {
    const [status, setStatus] = useState(current);
    const label = options.find(([value]) => value === status)?.[1];
    return (
        <div className="flex flex-wrap items-end gap-3">
            <Field id="resource-status" label="Nuevo estado">
                <Select
                    id="resource-status"
                    className="min-w-40"
                    value={status}
                    onChange={(event) => setStatus(event.target.value)}
                >
                    {options.map(([value, name]) => (
                        <option key={value} value={value}>
                            {name}
                        </option>
                    ))}
                </Select>
            </Field>
            <ConfirmDialog
                title="Cambiar estado"
                description={`¿Quieres guardar el estado «${label}»?`}
                trigger={
                    <Button type="button" variant="outline" disabled={status === current}>
                        Guardar estado
                    </Button>
                }
            >
                {(close) => (
                    <Form action={action} method="patch" onSuccess={close}>
                        {({ errors, processing }) => (
                            <>
                                <input type="hidden" name="status" value={status} />
                                {errors.status && <Alert tone="danger">{errors.status}</Alert>}
                                <div className="mt-3 flex flex-wrap justify-end gap-2">
                                    <ConfirmCancel asChild>
                                        <Button type="button" variant="outline" disabled={processing}>
                                            Cancelar
                                        </Button>
                                    </ConfirmCancel>
                                    <Button type="submit" busy={processing}>
                                        Confirmar cambio
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                )}
            </ConfirmDialog>
        </div>
    );
}

export const recordStatusOptions = [
    ['active', 'Activo'],
    ['inactive', 'Inactivo'],
    ['archived', 'Archivado'],
] as const;
