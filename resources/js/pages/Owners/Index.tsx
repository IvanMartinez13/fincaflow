import { ListFilters, RecordStatus, StatusSummary } from '../../components/ui/resource';
import { IconUsers } from '@tabler/icons-react';
import { Link } from '@inertiajs/react';
import { Card, EmptyState, Field, PageHeader, Pagination, Select, Table } from '../../components/ui/primitives';
import type { Owner } from './types';
export default function Index({
    owners,
    counts,
    filters,
    canManage,
}: {
    owners: { data: Owner[]; prev_page_url: string | null; next_page_url: string | null };
    counts: Record<string, number>;
    filters: Record<string, string | null>;
    canManage: boolean;
}) {
    return (
        <>
            <PageHeader
                title="Propietarios"
                actions={
                    canManage && (
                        <Link className="ui-button ui-button-primary" href="/owners/create">
                            Nuevo propietario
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
            <ListFilters action="/owners" query={filters.q} placeholder="Nombre, NIF o correo">
                <Field id="owner_type" label="Tipo">
                    <Select id="owner_type" name="owner_type" defaultValue={filters.owner_type ?? ''}>
                        <option value="">Todos</option>
                        <option value="individual">Persona física</option>
                        <option value="company">Persona jurídica</option>
                    </Select>
                </Field>
                <Field id="status" label="Estado">
                    <Select id="status" name="status" defaultValue={filters.status ?? ''}>
                        <option value="">Todos</option>
                        <option value="active">Activo</option>
                        <option value="inactive">Inactivo</option>
                        <option value="archived">Archivado</option>
                    </Select>
                </Field>
                <Field id="sort" label="Orden">
                    <Select id="sort" name="sort" defaultValue={filters.sort ?? ''}>
                        <option value="">Nombre A-Z</option>
                        <option value="name_desc">Nombre Z-A</option>
                        <option value="newest">Más recientes</option>
                    </Select>
                </Field>
            </ListFilters>
            {owners.data.length ? (
                <Card className="overflow-x-auto">
                    <Table stacked aria-label="Propietarios">
                        <thead>
                            <tr>
                                <th>Propietario</th>
                                <th>NIF / identificador</th>
                                <th>Correo</th>
                                <th>Estado</th>
                            </tr>
                        </thead>
                        <tbody>
                            {owners.data.map((o) => (
                                <tr key={o.id}>
                                    <th scope="row">
                                        <Link className="text-link" href={`/owners/${o.id}`}>
                                            {o.owner_type === 'company'
                                                ? o.company_name
                                                : `${o.first_name ?? ''} ${o.last_name ?? ''}`}
                                        </Link>
                                    </th>
                                    <td data-label="NIF / identificador">{o.tax_id ?? '—'}</td>
                                    <td data-label="Correo">{o.email ?? '—'}</td>
                                    <td data-label="Estado">
                                        <RecordStatus status={o.status} />
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                    <Pagination previous={owners.prev_page_url} next={owners.next_page_url} />
                </Card>
            ) : (
                <EmptyState
                    icon={<IconUsers />}
                    title="No hay propietarios"
                    description="No hay resultados para los filtros seleccionados."
                />
            )}
        </>
    );
}
