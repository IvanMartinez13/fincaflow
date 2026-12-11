import { ListFilters, RecordStatus, StatusSummary } from '../../components/ui/resource';
import { IconTool } from '@tabler/icons-react';
import { Link } from '@inertiajs/react';
import { Card, EmptyState, PageHeader, Pagination, Select, Table } from '../../components/ui/primitives';
const labels: Record<string, string> = {
    open: 'Abierta',
    in_progress: 'En curso',
    pending: 'Pendiente',
    resolved: 'Resuelta',
    closed: 'Cerrada',
    low: 'Baja',
    medium: 'Media',
    high: 'Alta',
    urgent: 'Urgente',
    plumbing: 'Fontanería',
    electricity: 'Electricidad',
    elevator: 'Ascensor',
    maintenance: 'Mantenimiento',
    cleaning: 'Limpieza',
    security: 'Seguridad',
    coexistence: 'Convivencia',
    structural: 'Estructural',
    other: 'Otra',
};
type IncidentRow = {
    id: string;
    title: string;
    reference: string;
    community: string;
    property: string | null;
    priority: string;
    status: string;
    category: string;
    reportedAt: string;
};
type Props = {
    incidents: { data: IncidentRow[]; prev_page_url: string | null; next_page_url: string | null };
    counts: { total: number; open: number; resolved: number };
    filters: Record<string, string | null>;
    communities: { id: string; name: string }[];
    properties: { id: string; reference: string }[];
    members: { id: string; name: string }[];
    canCreate: boolean;
};
export default function Index({ incidents, counts, filters, communities, properties, members, canCreate }: Props) {
    return (
        <>
            <PageHeader
                title="Incidencias"

                actions={
                    canCreate && (
                        <Link className="ui-button ui-button-primary" href="/incidents/create">
                            Nueva incidencia
                        </Link>
                    )
                }
            />
            <StatusSummary
                items={[
                    { label: 'Total', value: counts.total },
                    { label: 'Abiertas', value: counts.open },
                    { label: 'Resueltas', value: counts.resolved },
                ]}
            />
            <ListFilters action="/incidents" query={filters.q} placeholder="Referencia, título o descripción">
                <label className="grid gap-1 text-sm">
                    Comunidad
                    <Select name="community_id" defaultValue={filters.community_id ?? ''}>
                        <option value="">Todas</option>
                        {communities.map((c) => (
                            <option key={c.id} value={c.id}>
                                {c.name}
                            </option>
                        ))}
                    </Select>
                </label>
                <label className="grid gap-1 text-sm">
                    Inmueble
                    <Select name="property_id" defaultValue={filters.property_id ?? ''}>
                        <option value="">Todos</option>
                        {properties.map((p) => (
                            <option key={p.id} value={p.id}>
                                {p.reference}
                            </option>
                        ))}
                    </Select>
                </label>
                <label className="grid gap-1 text-sm">
                    Estado
                    <Select name="status" defaultValue={filters.status ?? ''}>
                        <option value="">Todos</option>
                        {['open', 'in_progress', 'pending', 'resolved', 'closed'].map((x) => (
                            <option key={x} value={x}>
                                {labels[x]}
                            </option>
                        ))}
                    </Select>
                </label>
                <label className="grid gap-1 text-sm">
                    Prioridad
                    <Select name="priority" defaultValue={filters.priority ?? ''}>
                        <option value="">Todas</option>
                        {['low', 'medium', 'high', 'urgent'].map((x) => (
                            <option key={x} value={x}>
                                {labels[x]}
                            </option>
                        ))}
                    </Select>
                </label>
                <label className="grid gap-1 text-sm">
                    Categoría
                    <Select name="category" defaultValue={filters.category ?? ''}>
                        <option value="">Todas</option>
                        {Object.keys(labels)
                            .filter((x) =>
                                [
                                    'plumbing',
                                    'electricity',
                                    'elevator',
                                    'maintenance',
                                    'cleaning',
                                    'security',
                                    'coexistence',
                                    'structural',
                                    'other',
                                ].includes(x),
                            )
                            .map((x) => (
                                <option key={x} value={x}>
                                    {labels[x]}
                                </option>
                            ))}
                    </Select>
                </label>
                <label className="grid gap-1 text-sm">
                    Responsable
                    <Select name="assigned_membership_id" defaultValue={filters.assigned_membership_id ?? ''}>
                        <option value="">Todos</option>
                        {members.map((member) => (
                            <option key={member.id} value={member.id}>
                                {member.name}
                            </option>
                        ))}
                    </Select>
                </label>
                <label className="grid gap-1 text-sm">
                    Seguimiento
                    <Select name="follow_up" defaultValue={filters.follow_up ?? ''}>
                        <option value="">Todas</option>
                        <option value="open">Sin resolver</option>
                        <option value="overdue">Fuera de plazo</option>
                        <option value="unassigned">Sin responsable</option>
                        <option value="mine">Asignadas a mí</option>
                    </Select>
                </label>
                <label className="grid gap-1 text-sm">
                    Orden
                    <Select name="sort" defaultValue={filters.sort ?? ''}>
                        <option value="">Más recientes</option>
                        <option value="oldest">Más antiguas</option>
                        <option value="priority">Prioridad</option>
                        <option value="due_date">Fecha límite</option>
                    </Select>
                </label>
            </ListFilters>
            {incidents.data.length ? (
                <Card className="overflow-hidden">
                    <Table stacked aria-label="Incidencias">
                        <thead>
                            <tr>
                                {['Incidencia', 'Comunidad / inmueble', 'Prioridad', 'Estado', 'Fecha'].map((label) => (
                                    <th key={label}>{label}</th>
                                ))}
                            </tr>
                        </thead>
                        <tbody>
                            {incidents.data.map((i: IncidentRow) => (
                                <tr key={i.id}>
                                    <th scope="row">
                                        <Link className="text-link" href={`/incidents/${i.id}`}>
                                            {i.title}
                                        </Link>
                                        <span className="block text-xs font-normal text-muted">
                                            {i.reference} · {labels[i.category]}
                                        </span>
                                    </th>
                                    <td data-label="Comunidad / inmueble">
                                        {i.community}
                                        {i.property ? ` · ${i.property}` : ''}
                                    </td>
                                    <td data-label="Prioridad">
                                        <RecordStatus status={i.priority} label={labels[i.priority]} />
                                    </td>
                                    <td data-label="Estado">
                                        <RecordStatus status={i.status} label={labels[i.status]} />
                                    </td>
                                    <td data-label="Fecha">{String(i.reportedAt).slice(0, 10)}</td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                    <Pagination previous={incidents.prev_page_url} next={incidents.next_page_url} />
                </Card>
            ) : (
                <EmptyState
                    icon={<IconTool aria-hidden />}
                    title="No hay incidencias"
                    description="Cambia los filtros para consultar otros resultados."
                />
            )}
        </>
    );
}
