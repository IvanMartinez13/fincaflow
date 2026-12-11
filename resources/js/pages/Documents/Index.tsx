import { ListFilters, RecordStatus, StatusSummary } from '../../components/ui/resource';
import { Link } from '@inertiajs/react';
import { IconFiles } from '@tabler/icons-react';
import { Card, EmptyState, PageHeader, Pagination, Select, Table } from '../../components/ui/primitives';

type DocumentRow = {
    id: string;
    title: string;
    filename: string;
    categoryLabel: string;
    status: string;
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
            <PageHeader
                title="Documentos"
                actions={
                    canCreate && (
                        <Link className="ui-button ui-button-primary" href="/documents/create">
                            Subir documento
                        </Link>
                    )
                }
            />
            <StatusSummary
                items={[
                    { label: 'Total', value: counts.total },
                    { label: 'Activos', value: counts.active },
                    { label: 'Archivados', value: counts.archived },
                ]}
            />
            <ListFilters action="/documents" query={filters.q} placeholder="Título, descripción o archivo">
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
            </ListFilters>
            {documents.data.length ? (
                <Card className="overflow-hidden">
                    <Table stacked aria-label="Documentos">
                        <thead>
                            <tr>
                                <th>Documento</th>
                                <th>Categoría</th>
                                <th>Asociación</th>
                                <th>Fecha</th>
                                <th>Estado</th>
                            </tr>
                        </thead>
                        <tbody>
                            {documents.data.map((document) => (
                                <tr key={document.id}>
                                    <th scope="row">
                                        <Link
                                            className="text-link inline-flex items-center gap-2"
                                            href={`/documents/${document.id}`}
                                        >
                                            <IconFiles className="size-4 shrink-0" aria-hidden />
                                            {document.title}
                                        </Link>
                                        <span className="block text-xs font-normal text-muted">
                                            {document.filename}
                                        </span>
                                    </th>
                                    <td data-label="Categoría" className="sm:whitespace-nowrap">
                                        {document.categoryLabel}
                                    </td>
                                    <td data-label="Asociación">
                                        {[document.community, document.property, document.incident, document.owner]
                                            .filter(Boolean)
                                            .join(' · ') || 'Documento general'}
                                    </td>
                                    <td data-label="Fecha" className="tabular-nums sm:whitespace-nowrap">
                                        {document.documentDate || '—'}
                                    </td>
                                    <td data-label="Estado">
                                        <RecordStatus status={document.status} label={document.statusLabel} />
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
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
