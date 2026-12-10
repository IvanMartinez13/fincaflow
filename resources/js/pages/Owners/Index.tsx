import { IconUsers } from '@tabler/icons-react';
import { Form, Link } from '@inertiajs/react';
import { Card, EmptyState, Field, PageHeader, Pagination, Select, Table } from '../../components/ui/primitives';
import { TextField } from '../../components/admin-fields';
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
            <div className="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-4">
                {[
                    ['total', 'Total'],
                    ['active', 'Activos'],
                    ['inactive', 'Inactivos'],
                    ['archived', 'Archivados'],
                ].map(([k, l]) => (
                    <Card key={k} className="p-4">
                        <p className="text-sm text-muted">{l}</p>
                        <p className="mt-1 text-2xl font-semibold">{counts[k]}</p>
                    </Card>
                ))}
            </div>
            <Card className="mb-5 p-4">
                <Form action="/owners" method="get" className="grid items-end gap-3 md:grid-cols-4">
                    <TextField name="q" label="Buscar" defaultValue={filters.q ?? ''} />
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
                    <button className="ui-button ui-button-primary">Filtrar</button>
                </Form>
            </Card>
            {owners.data.length ? (
                <Card className="overflow-x-auto">
                    <Table>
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
                                    <th>
                                        <Link className="text-link" href={`/owners/${o.id}`}>
                                            {o.owner_type === 'company'
                                                ? o.company_name
                                                : `${o.first_name ?? ''} ${o.last_name ?? ''}`}
                                        </Link>
                                    </th>
                                    <td>{o.tax_id ?? '—'}</td>
                                    <td>{o.email ?? '—'}</td>
                                    <td>
                                        {{ active: 'Activo', inactive: 'Inactivo', archived: 'Archivado' }[o.status]}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                </Card>
            ) : (
                <EmptyState
                    icon={<IconUsers />}
                    title="No hay propietarios"
                    description="No hay resultados para los filtros seleccionados."
                />
            )}
            <Pagination previous={owners.prev_page_url} next={owners.next_page_url} />
        </>
    );
}
