import { IconBuildingCommunity } from '@tabler/icons-react';
import { Form, Link } from '@inertiajs/react';
import { Card, EmptyState, Field, PageHeader, Pagination, Select, Table } from '../../components/ui/primitives';
import { TextField } from '../../components/admin-fields';
import type { Paginated } from '../../types/administration';
import type { Community } from './types';

export default function Index({
    communities,
    counts,
    filters,
    canManage,
}: {
    communities: Paginated<Community>;
    counts: Record<string, number>;
    filters: Record<string, string | null>;
    canManage: boolean;
}) {
    return (
        <>
            <PageHeader
                title="Comunidades"
                actions={
                    canManage && (
                        <Link className="ui-button ui-button-primary" href="/communities/create">
                            Nueva comunidad
                        </Link>
                    )
                }
            />
            <div className="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-4">
                {[
                    ['total', 'Total'],
                    ['active', 'Activas'],
                    ['inactive', 'Inactivas'],
                    ['archived', 'Archivadas'],
                ].map(([key, label]) => (
                    <Card key={key} className="p-4">
                        <p className="text-sm text-muted">{label}</p>
                        <p className="mt-1 text-2xl font-semibold">{counts[key]}</p>
                    </Card>
                ))}
            </div>
            <Card className="mb-5 p-4">
                <Form action="/communities" method="get" className="grid items-end gap-3 md:grid-cols-4">
                    <TextField name="q" label="Buscar" defaultValue={filters.q ?? ''} />
                    <TextField name="city" label="Municipio" defaultValue={filters.city ?? ''} />
                    <Field id="status" label="Estado">
                        <Select id="status" name="status" defaultValue={filters.status ?? ''}>
                            <option value="">Todos</option>
                            <option value="active">Activa</option>
                            <option value="inactive">Inactiva</option>
                            <option value="archived">Archivada</option>
                        </Select>
                    </Field>
                    <Field id="sort" label="Orden">
                        <Select id="sort" name="sort" defaultValue={filters.sort ?? ''}>
                            <option value="">Nombre de A a Z</option>
                            <option value="name_desc">Nombre de Z a A</option>
                            <option value="newest">Más recientes</option>
                        </Select>
                    </Field>
                    <button type="submit" className="ui-button ui-button-primary">
                        Filtrar
                    </button>
                </Form>
            </Card>
            {communities.data.length ? (
                <Card className="overflow-hidden">
                    <Table aria-label="Comunidades">
                        <thead>
                            <tr>
                                <th>Comunidad</th>
                                <th>Referencia</th>
                                <th>Municipio</th>
                                <th>Estado</th>
                            </tr>
                        </thead>
                        <tbody>
                            {communities.data.map((community) => (
                                <tr key={community.id}>
                                    <th>
                                        <Link className="text-link" href={'/communities/' + community.id}>
                                            {community.name}
                                        </Link>
                                    </th>
                                    <td>{community.code}</td>
                                    <td>{community.city}</td>
                                    <td>
                                        {community.status === 'active'
                                            ? 'Activa'
                                            : community.status === 'inactive'
                                              ? 'Inactiva'
                                              : 'Archivada'}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                </Card>
            ) : (
                <EmptyState
                    icon={<IconBuildingCommunity />}
                    title="No hay comunidades"
                    description="No hay resultados para los filtros seleccionados."
                />
            )}
            <Pagination previous={communities.prev_page_url} next={communities.next_page_url} />
        </>
    );
}
