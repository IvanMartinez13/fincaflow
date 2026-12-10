import { Form, Link } from '@inertiajs/react';
import { IconBuilding, IconPlus } from '@tabler/icons-react';
import { FilterActions, StatusBadge, StatusSelect, TextField } from '../../components/admin-fields';
import { Card, EmptyState, Field, PageHeader, Pagination, Select, Table } from '../../components/ui/primitives';
import { type OrganizationRecord, type Paginated, formatDate } from '../../types/administration';

export default function Organizations({
    organizations,
    filters,
}: {
    organizations: Paginated<OrganizationRecord>;
    filters: { q: string | null; status: string | null; sort: string | null };
}) {
    return (
        <>
            <PageHeader
                title="Organizaciones"
                actions={
                    <Link href="/admin/organizations/create" className="ui-button ui-button-primary">
                        <IconPlus className="size-4" aria-hidden />
                        Nueva organización
                    </Link>
                }
            />
            <Card className="mb-5 p-4">
                <Form
                    action="/admin/organizations"
                    method="get"
                    className="grid items-end gap-3 sm:grid-cols-2 xl:grid-cols-[minmax(12rem,2fr)_1fr_1fr_auto]"
                >
                    <TextField
                        name="q"
                        label="Buscar por nombre o identificador"
                        type="search"
                        defaultValue={filters.q ?? ''}
                    />
                    <StatusSelect id="organization-status" initial={filters.status} filter />
                    <Field id="sort" label="Orden">
                        <Select id="sort" name="sort" defaultValue={filters.sort ?? ''}>
                            <option value="">Nombre de A a Z</option>
                            <option value="name_desc">Nombre de Z a A</option>
                            <option value="newest">Más recientes</option>
                        </Select>
                    </Field>
                    <FilterActions reset="/admin/organizations" />
                </Form>
            </Card>
            {organizations.data.length ? (
                <Card className="overflow-hidden">
                    <Table aria-label="Organizaciones">
                        <thead className="border-b border-line bg-canvas text-xs text-muted">
                            <tr>
                                <th scope="col">Organización</th>
                                <th scope="col">Estado</th>
                                <th scope="col">Creación</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line">
                            {organizations.data.map((org) => (
                                <tr key={org.id}>
                                    <th scope="row">
                                        <Link className="text-link" href={'/admin/organizations/' + org.id}>
                                            {org.name}
                                        </Link>
                                        <span className="block text-xs font-normal text-muted">{org.slug}</span>
                                    </th>
                                    <td>
                                        <StatusBadge active={org.status === 'active'} />
                                    </td>
                                    <td>{formatDate(org.createdAt)}</td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                </Card>
            ) : (
                <EmptyState
                    icon={<IconBuilding className="size-6" aria-hidden />}
                    title="Sin organizaciones que mostrar"
                    description="Ajusta los filtros o crea una organización."
                />
            )}
            <Pagination previous={organizations.prev_page_url} next={organizations.next_page_url} />
        </>
    );
}
