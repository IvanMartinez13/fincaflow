import { Form, Link } from '@inertiajs/react';
import { IconMail, IconUsers } from '@tabler/icons-react';
import { FilterActions, StatusBadge, TextField } from '../../components/admin-fields';
import { Badge, Card, EmptyState, Field, PageHeader, Pagination, Select, Table } from '../../components/ui/primitives';
import type { Account, Paginated } from '../../types/administration';

export default function Users({
    users,
    filters,
}: {
    users: Paginated<Account>;
    filters: { q: string | null; active: boolean | null };
}) {
    return (
        <>
            <PageHeader
                title="Usuarios"
                actions={
                    <Link href="/admin/invitations" className="ui-button ui-button-primary">
                        <IconMail aria-hidden className="size-4" />
                        Invitar usuario
                    </Link>
                }
            />
            <Card className="mb-5 p-4">
                <Form
                    action="/admin/users"
                    method="get"
                    className="grid items-end gap-3 md:grid-cols-[minmax(12rem,2fr)_1fr_auto]"
                >
                    <TextField
                        name="q"
                        label="Buscar por nombre o correo"
                        type="search"
                        defaultValue={filters.q ?? ''}
                    />
                    <Field id="filter-active" label="Estado">
                        <Select
                            id="filter-active"
                            name="active"
                            defaultValue={filters.active === null ? '' : String(filters.active)}
                        >
                            <option value="">Todos los estados</option>
                            <option value="true">Activos</option>
                            <option value="false">Inactivos</option>
                        </Select>
                    </Field>
                    <FilterActions reset="/admin/users" />
                </Form>
            </Card>
            {users.data.length ? (
                <Card className="overflow-hidden">
                    <Table aria-label="Usuarios">
                        <thead className="border-b border-line bg-canvas text-xs text-muted">
                            <tr>
                                <th scope="col">Cuenta</th>
                                <th scope="col">Estado</th>
                                <th scope="col">Acceso global</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line">
                            {users.data.map((user) => (
                                <tr key={user.id}>
                                    <th scope="row">
                                        <Link className="text-link" href={'/admin/users/' + user.id}>
                                            {user.name}
                                        </Link>
                                        <span className="block wrap-anywhere text-xs font-normal text-muted">
                                            {user.email}
                                        </span>
                                    </th>
                                    <td>
                                        <StatusBadge active={user.active} />
                                    </td>
                                    <td>
                                        {user.superadmin ? <Badge tone="info">Superadministrador</Badge> : 'Usuario'}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                </Card>
            ) : (
                <EmptyState
                    icon={<IconUsers aria-hidden className="size-6" />}
                    title="Sin usuarios que mostrar"
                    description="Ajusta los filtros o invita a una persona."
                />
            )}
            <Pagination previous={users.prev_page_url} next={users.next_page_url} />
        </>
    );
}
