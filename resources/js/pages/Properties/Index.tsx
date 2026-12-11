import { ListFilters, RecordStatus, StatusSummary } from '../../components/ui/resource';
import { IconDoor } from '@tabler/icons-react';
import { Link } from '@inertiajs/react';
import { Card, EmptyState, Field, PageHeader, Pagination, Select, Table } from '../../components/ui/primitives';
import { type Property, propertyTypes } from './types';
export default function Index({
    properties,
    counts,
    filters,
    canManage,
}: {
    properties: { data: Property[]; prev_page_url: string | null; next_page_url: string | null };
    counts: Record<string, number>;
    filters: Record<string, string | null>;
    canManage: boolean;
}) {
    return (
        <>
            <PageHeader
                title="Inmuebles"
                actions={
                    canManage && (
                        <Link className="ui-button ui-button-primary" href="/properties/create">
                            Nuevo inmueble
                        </Link>
                    )
                }
            />
            <StatusSummary
                items={[
                    { label: 'Total', value: counts.total },
                    { label: 'Activos', value: counts.active },
                    { label: 'Inactivos', value: counts.inactive },
                    { label: 'Archivados', value: counts.archived },
                ]}
            />
            <ListFilters action="/properties" query={filters.q} placeholder="Referencia, nombre o catastro">
                <Field id="status" label="Estado">
                    <Select id="status" name="status" defaultValue={filters.status ?? ''}>
                        <option value="">Todos</option>
                        <option value="active">Activo</option>
                        <option value="inactive">Inactivo</option>
                        <option value="archived">Archivado</option>
                    </Select>
                </Field>
                <Field id="property_type" label="Tipo">
                    <Select id="property_type" name="property_type" defaultValue={filters.property_type ?? ''}>
                        <option value="">Todos</option>
                        {Object.entries(propertyTypes).map(([t, label]) => (
                            <option key={t} value={t}>
                                {label}
                            </option>
                        ))}
                    </Select>
                </Field>
                {filters.community_id && <input type="hidden" name="community_id" value={filters.community_id} />}
                <Field id="ownership" label="Titularidad">
                    <Select id="ownership" name="ownership" defaultValue={filters.ownership ?? ''}>
                        <option value="">Todas</option>
                        <option value="incomplete">Vigente incompleta</option>
                    </Select>
                </Field>
                <Field id="sort" label="Orden">
                    <Select id="sort" name="sort" defaultValue={filters.sort ?? ''}>
                        <option value="">Referencia A-Z</option>
                        <option value="reference_desc">Referencia Z-A</option>
                        <option value="newest">Más recientes</option>
                    </Select>
                </Field>
            </ListFilters>
            {properties.data.length ? (
                <Card className="overflow-hidden">
                    <Table stacked aria-label="Inmuebles">
                        <thead>
                            <tr>
                                <th>Inmueble</th>
                                <th>Tipo</th>
                                <th>Comunidad</th>
                                <th>Estado</th>
                            </tr>
                        </thead>
                        <tbody>
                            {properties.data.map((p) => (
                                <tr key={p.id}>
                                    <th scope="row">
                                        <Link className="text-link" href={`/properties/${p.id}`}>
                                            {p.name || p.reference}
                                        </Link>
                                        {p.name && (
                                            <span className="block text-xs font-normal text-muted">{p.reference}</span>
                                        )}
                                    </th>
                                    <td data-label="Tipo">{propertyTypes[p.property_type]}</td>
                                    <td data-label="Comunidad">{p.community?.name ?? '—'}</td>
                                    <td data-label="Estado">
                                        <RecordStatus status={p.status} />
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                    <Pagination previous={properties.prev_page_url} next={properties.next_page_url} />
                </Card>
            ) : (
                <EmptyState
                    icon={<IconDoor />}
                    title="No hay inmuebles"
                    description="No hay resultados para los filtros seleccionados."
                />
            )}
        </>
    );
}
