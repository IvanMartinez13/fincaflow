import { Form, Link } from '@inertiajs/react';
import { StatusBadge, TextField } from '../../components/admin-fields';
import { ConfirmCancel, ConfirmDialog } from '../../components/ui/overlays';
import {
    Alert,
    Badge,
    Button,
    Card,
    Field,
    PageHeader,
    Pagination,
    Select,
    Table,
} from '../../components/ui/primitives';
import { type Account, type Paginated, formatDate } from '../../types/administration';
import { type MembershipRole, type MembershipStatus, roleLabels } from '../../types/organization';

interface Membership {
    id: string;
    name: string;
    role: MembershipRole;
    status: MembershipStatus;
}

export default function User({ account, memberships }: { account: Account; memberships: Paginated<Membership> }) {
    const path = '/admin/users/' + account.id;
    return (
        <>
            <PageHeader
                title={account.name}
                description={account.email}
                actions={<StatusBadge active={account.active} />}
            />
            <div className="grid items-start gap-5 lg:grid-cols-2">
                <Card className="p-5">
                    <h2 className="mb-4 font-semibold">Datos de la cuenta</h2>
                    <Form action={path} method="patch" className="grid gap-4" noValidate>
                        {({ errors, processing }) => (
                            <>
                                <TextField
                                    name="name"
                                    label="Nombre"
                                    defaultValue={account.name}
                                    error={errors.name}
                                    required
                                />
                                <TextField
                                    name="email"
                                    label="Correo electrónico"
                                    type="email"
                                    defaultValue={account.email}
                                    error={errors.email}
                                    required
                                />
                                <Button type="submit" className="justify-self-start" busy={processing}>
                                    Guardar datos
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>
                <Card className="p-5">
                    <h2 className="mb-4 font-semibold">Acceso a FincaFlow</h2>
                    <dl className="mb-4 grid grid-cols-2 gap-3 text-sm">
                        <div>
                            <dt className="mb-1 text-muted">Creación</dt>
                            <dd>{formatDate(account.createdAt)}</dd>
                        </div>
                        <div>
                            <dt className="mb-1 text-muted">Último cambio</dt>
                            <dd>{formatDate(account.updatedAt)}</dd>
                        </div>
                        <div>
                            <dt className="mb-1 text-muted">Privilegio global</dt>
                            <dd>{account.superadmin ? <Badge tone="info">Superadministrador</Badge> : 'Usuario'}</dd>
                        </div>
                    </dl>
                    <ConfirmDialog
                        title="Modificar acceso"
                        description="Desactivar la cuenta revoca sus sesiones. El privilegio global da acceso al área de administración."
                        trigger={<Button variant="outline">Modificar acceso</Button>}
                    >
                        {(close) => (
                            <Form
                                action={path + '/access'}
                                method="patch"
                                className="mt-2 grid gap-4"
                                onSuccess={close}
                            >
                                {({ errors, processing }) => (
                                    <>
                                        {errors.access && <Alert tone="danger">{errors.access}</Alert>}
                                        <Field id="account-active" label="Estado" error={errors.active}>
                                            <Select
                                                id="account-active"
                                                name="active"
                                                defaultValue={String(account.active)}
                                            >
                                                <option value="true">Activa</option>
                                                <option value="false">Inactiva</option>
                                            </Select>
                                        </Field>
                                        <Field
                                            id="account-superadmin"
                                            label="Privilegio global"
                                            error={errors.superadmin}
                                        >
                                            <Select
                                                id="account-superadmin"
                                                name="superadmin"
                                                defaultValue={String(account.superadmin)}
                                            >
                                                <option value="false">Usuario</option>
                                                <option value="true">Superadministrador</option>
                                            </Select>
                                        </Field>
                                        <div className="flex flex-wrap justify-end gap-2">
                                            <ConfirmCancel asChild>
                                                <Button variant="outline" disabled={processing}>
                                                    Cancelar
                                                </Button>
                                            </ConfirmCancel>
                                            <Button type="submit" busy={processing}>
                                                Guardar acceso
                                            </Button>
                                        </div>
                                    </>
                                )}
                            </Form>
                        )}
                    </ConfirmDialog>
                </Card>
            </div>
            <Card className="mt-5 overflow-hidden">
                <h2 className="px-5 py-4 font-semibold">Organizaciones</h2>
                {memberships.data.length ? (
                    <Table stacked aria-label="Organizaciones de la cuenta">
                        <thead className="border-b border-line bg-canvas text-xs text-muted">
                            <tr>
                                <th scope="col">Organización</th>
                                <th scope="col">Rol</th>
                                <th scope="col">Membresía</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line">
                            {memberships.data.map((membership) => (
                                <tr key={membership.id}>
                                    <th scope="row">
                                        <Link href={'/admin/organizations/' + membership.id} className="text-link">
                                            {membership.name}
                                        </Link>
                                    </th>
                                    <td data-label="Rol">{roleLabels[membership.role]}</td>
                                    <td data-label="Membresía">
                                        <StatusBadge active={membership.status === 'active'} />
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                ) : (
                    <p className="px-5 pb-5 text-sm text-muted">
                        Esta cuenta no pertenece a ninguna organización en esta página.
                    </p>
                )}
                <Pagination previous={memberships.prev_page_url} next={memberships.next_page_url} />
            </Card>
        </>
    );
}
