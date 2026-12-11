import { ListFilters, RecordStatus, StatusSummary } from '../../components/ui/resource';
import { IconBuildingCommunity } from '@tabler/icons-react';
import { Link } from '@inertiajs/react';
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
            <StatusSummary
                items={[
                    { label: 'Total', value: counts.total },
                    { label: 'Activas', value: counts.active },
                    { label: 'Inactivas', value: counts.inactive },
                    { label: 'Archivadas', value: counts.archived },
                ]}
            />
            <ListFilters action="/communities" query={filters.q} placeholder="Nombre, referencia o dirección">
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
            </ListFilters>
            {communities.data.length ? (
                <Card className="overflow-hidden">
                    <Table stacked aria-label="Comunidades">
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
                                    <th scope="row">
                                        <Link className="text-link" href={'/communities/' + community.id}>
                                            {community.name}
                                        </Link>
                                    </th>
                                    <td data-label="Referencia">{community.code}</td>
                                    <td data-label="Municipio">{community.city}</td>
                                    <td data-label="Estado">
                                        <RecordStatus
                                            status={community.status}
                                            label={
                                                { active: 'Activa', inactive: 'Inactiva', archived: 'Archivada' }[
                                                    community.status
                                                ]
                                            }
                                        />
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                    <Pagination previous={communities.prev_page_url} next={communities.next_page_url} />
                </Card>
            ) : (
                <EmptyState
                    icon={<IconBuildingCommunity />}
                    title="No hay comunidades"
                    description="No hay resultados para los filtros seleccionados."
                />
            )}
        </>
    );
}
