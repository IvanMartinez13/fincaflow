import { IconDoor } from '@tabler/icons-react';
import { Form, Link } from '@inertiajs/react';
import { Card, EmptyState, Field, PageHeader, Pagination, Select, Table } from '../../components/ui/primitives';
import { TextField } from '../../components/admin-fields';
import type { Property } from './types';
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
            <div className="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-4">
                {[
                    ['total', 'Total'],
                    ['active', 'Activos'],
                    ['inactive', 'Inactivos'],
                    ['archived', 'Archivados'],
                ].map(([k, l]) => (
                    <Card key={k} className="p-4">
                        <p className="text-sm text-muted">{l}</p>
                        <p className="text-2xl font-semibold">{counts[k]}</p>
                    </Card>
                ))}
            </div>
            <Card className="mb-5 p-4">
                <Form action="/properties" method="get" className="grid items-end gap-3 md:grid-cols-4">
                    <TextField name="q" label="Buscar" defaultValue={filters.q ?? ''} />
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
                            {['residential', 'commercial', 'garage', 'storage', 'office', 'other'].map((t) => (
                                <option key={t} value={t}>
                                    {t}
                                </option>
                            ))}
                        </Select>
                    </Field>
                    <Field id="sort" label="Orden">
                        <Select id="sort" name="sort" defaultValue={filters.sort ?? ''}>
                            <option value="">Referencia A-Z</option>
                            <option value="reference_desc">Referencia Z-A</option>
                            <option value="newest">Más recientes</option>
                        </Select>
                    </Field>
                    <button className="ui-button ui-button-primary">Filtrar</button>
                </Form>
            </Card>
            {properties.data.length ? (
                <Card className="overflow-hidden">
                    <Table>
                        <thead>
                            <tr>
                                <th>Referencia</th>
                                <th>Inmueble</th>
                                <th>Comunidad</th>
                                <th>Estado</th>
                            </tr>
                        </thead>
                        <tbody>
                            {properties.data.map((p) => (
                                <tr key={p.id}>
                                    <th>
                                        <Link className="text-link" href={`/properties/${p.id}`}>
                                            {p.reference}
                                        </Link>
                                    </th>
                                    <td>{p.name ?? p.property_type}</td>
                                    <td>{p.community?.name}</td>
                                    <td>{p.status}</td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                </Card>
            ) : (
                <EmptyState
                    icon={<IconDoor />}
                    title="No hay inmuebles"
                    description="No hay resultados para los filtros seleccionados."
                />
            )}
            <Pagination previous={properties.prev_page_url} next={properties.next_page_url} />
        </>
    );
}
