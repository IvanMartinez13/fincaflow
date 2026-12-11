import { Form, Link } from '@inertiajs/react';
import { IconFiles } from '@tabler/icons-react';
import { Card, EmptyState, Pagination, Select } from '../../components/ui/primitives';
import { TextField } from '../../components/admin-fields';

type DocumentRow = {
    id: string;
    title: string;
    filename: string;
    categoryLabel: string;
    statusLabel: string;
    community?: string | null;
    property?: string | null;
    incident?: string | null;
    owner?: string | null;
    documentDate?: string | null;
};

export default function Index({
    documents,
    counts,
    filters,
    canCreate,
}: {
    documents: { data: DocumentRow[]; prev_page_url: string | null; next_page_url: string | null };
    counts: Record<string, number>;
    filters: Record<string, string | null>;
    canCreate: boolean;
}) {
    return (
        <>
            <header className="mb-6 flex flex-wrap items-end justify-between gap-4">
                <div>
                    <h1 className="text-2xl font-semibold tracking-tight sm:text-[1.75rem]">Documentos</h1>
                    <p className="mt-1.5 text-sm text-muted">Archivos disponibles en tu ámbito de acceso.</p>
                </div>
                {canCreate && (
                    <Link className="ui-button ui-button-primary" href="/documents/create">
                        Subir documento
                    </Link>
                )}
            </header>
            <div className="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-3">
                {[
                    ['total', 'Total'],
                    ['active', 'Activos'],
                    ['archived', 'Archivados'],
                ].map(([key, label]) => (
                    <Card key={key} className="p-4">
                        <p className="text-sm text-muted">{label}</p>
                        <p className="text-2xl font-semibold">{counts[key]}</p>
                    </Card>
                ))}
            </div>
            <Card className="mb-5 p-4">
                <Form action="/documents" method="get" className="grid items-end gap-3 sm:grid-cols-2 lg:grid-cols-4">
                    <TextField name="q" label="Buscar" defaultValue={filters.q ?? ''} />
                    <label className="grid gap-1 text-sm">
                        Categoría
                        <Select name="category" defaultValue={filters.category ?? ''}>
                            <option value="">Todas</option>
                            {[
                                ['minutes', 'Actas'],
                                ['contract', 'Contratos'],
                                ['invoice', 'Facturas'],
                                ['quotation', 'Presupuestos'],
                                ['insurance', 'Seguros'],
                                ['certificate', 'Certificados'],
                                ['maintenance', 'Mantenimiento'],
                                ['photograph', 'Fotografías'],
                                ['other', 'Otros'],
                            ].map(([value, label]) => (
                                <option key={value} value={value}>
                                    {label}
                                </option>
                            ))}
                        </Select>
                    </label>
                    <label className="grid gap-1 text-sm">
                        Estado
                        <Select name="status" defaultValue={filters.status ?? ''}>
                            <option value="">Todos</option>
                            <option value="active">Activo</option>
                            <option value="archived">Archivado</option>
                        </Select>
                    </label>
                    <label className="grid gap-1 text-sm">
                        Orden
                        <Select name="sort" defaultValue={filters.sort ?? ''}>
                            <option value="">Más recientes</option>
                            <option value="oldest">Más antiguos</option>
                            <option value="title">Título A-Z</option>
                            <option value="date">Fecha del documento</option>
                        </Select>
                    </label>
                    <button className="ui-button ui-button-primary sm:col-span-2 lg:col-span-4">Filtrar</button>
                </Form>
            </Card>
            {documents.data.length ? (
                <Card className="overflow-hidden">
                    <div className="divide-y divide-line">
                        {documents.data.map((document) => (
                            <Link
                                key={document.id}
                                href={`/documents/${document.id}`}
                                className="flex flex-wrap items-center justify-between gap-3 px-5 py-4 hover:bg-canvas"
                            >
                                <span className="min-w-0">
                                    <strong className="block truncate">{document.title}</strong>
                                    <span className="text-sm text-muted">{document.filename}</span>
                                    <span className="mt-1 block text-xs text-muted">
                                        {[document.community, document.property, document.incident, document.owner]
                                            .filter(Boolean)
                                            .join(' · ') || 'Documento general'}
                                    </span>
                                </span>
                                <span className="text-sm text-muted">
                                    {document.categoryLabel} · {document.statusLabel}
                                </span>
                            </Link>
                        ))}
                    </div>
                    <Pagination previous={documents.prev_page_url} next={documents.next_page_url} />
                </Card>
            ) : (
                <EmptyState
                    icon={<IconFiles />}
                    title="No hay documentos"
                    description="Prueba a cambiar los filtros o sube un documento."
                />
            )}
        </>
    );
}
