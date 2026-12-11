import { Form, Link } from '@inertiajs/react';
import { Card, PageHeader, Select } from '../../components/ui/primitives';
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
export default function Index({ incidents, counts, filters, communities, properties, members, canCreate }: any) {
    return (
        <>
            <PageHeader
                title="Incidencias"
                description={`${counts.total} en total · ${counts.open} abiertas · ${counts.resolved} resueltas`}
                actions={
                    canCreate && (
                        <Link className="ui-button ui-button-primary" href="/incidents/create">
                            Nueva incidencia
                        </Link>
                    )
                }
            />
            <Card className="mb-5 p-4">
                <Form action="/incidents" method="get" className="grid items-end gap-3 sm:grid-cols-2 lg:grid-cols-4">
                    <label className="grid gap-1 text-sm">
                        Buscar
                        <input
                            className="ui-field"
                            name="q"
                            defaultValue={filters.q ?? ''}
                            placeholder="Referencia, título o descripción"
                        />
                    </label>
                    <label className="grid gap-1 text-sm">
                        Comunidad
                        <Select name="community_id" defaultValue={filters.community_id ?? ''}>
                            <option value="">Todas</option>
                            {communities.map((c: any) => (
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
                            {properties.map((p: any) => (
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
                            {members.map((member: any) => (
                                <option key={member.id} value={member.id}>
                                    {member.name}
                                </option>
                            ))}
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
                    <button className="ui-button ui-button-primary">Filtrar</button>
                </Form>
            </Card>
            <Card className="overflow-x-auto">
                <table className="w-full min-w-[760px] text-left text-sm">
                    <thead>
                        <tr>
                            {['Referencia', 'Incidencia', 'Comunidad / inmueble', 'Prioridad', 'Estado', 'Fecha'].map(
                                (x) => (
                                    <th className="p-3" key={x}>
                                        {x}
                                    </th>
                                ),
                            )}
                        </tr>
                    </thead>
                    <tbody>
                        {incidents.data.map((i: any) => (
                            <tr className="border-t border-line" key={i.id}>
                                <td className="p-3 font-medium">{i.reference}</td>
                                <td className="p-3">
                                    <Link className="text-link" href={`/incidents/${i.id}`}>
                                        {i.title}
                                    </Link>
                                    <div className="text-muted">{labels[i.category]}</div>
                                </td>
                                <td className="p-3">
                                    {i.community}
                                    {i.property ? ` · ${i.property}` : ''}
                                </td>
                                <td className="p-3">{labels[i.priority]}</td>
                                <td className="p-3">{labels[i.status]}</td>
                                <td className="p-3">{String(i.reportedAt).slice(0, 10)}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>
                <div className="flex justify-between p-4">
                    {incidents.prev_page_url && (
                        <Link className="ui-button ui-button-outline" href={incidents.prev_page_url}>
                            Anterior
                        </Link>
                    )}
                    <span className="text-sm text-muted">Página de resultados</span>
                    {incidents.next_page_url && (
                        <Link className="ui-button ui-button-outline" href={incidents.next_page_url}>
                            Siguiente
                        </Link>
                    )}
                </div>
            </Card>
        </>
    );
}
