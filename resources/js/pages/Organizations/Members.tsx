import { ListFilters } from '../../components/ui/resource';
import { Form, Link } from '@inertiajs/react';
import { IconMail, IconPencil, IconUser, IconUsers } from '@tabler/icons-react';
import { RoleSelect, StatusBadge, StatusSelect } from '../../components/admin-fields';
import { ConfirmCancel, ConfirmDialog } from '../../components/ui/overlays';
import { Alert, Button, Card, EmptyState, PageHeader, Pagination, Table } from '../../components/ui/primitives';
import type { Paginated } from '../../types/administration';
import {
    type MembershipRole,
    type MembershipStatus,
    type OrganizationSummary,
    roleLabels,
} from '../../types/organization';

interface Member {
    id: string;
    name: string;
    email: string;
    role: MembershipRole;
    status: MembershipStatus;
}
interface Props {
    organization: OrganizationSummary;
    members: Paginated<Member>;
    canDeactivate: boolean;
    canInvite: boolean;
    filters: { q: string | null; role: MembershipRole | null; status: MembershipStatus | null };
}

export default function Members({ organization, members, canDeactivate, canInvite, filters }: Props) {
    const organizationPath = '/organizations/' + encodeURIComponent(organization.slug);
    const membersPath = organizationPath + '/members';
    return (
        <>
            <PageHeader
                title="Equipo"
                description={organization.name}
                actions={
                    canInvite && (
                        <Link href={organizationPath + '/invitations'} className="ui-button ui-button-primary">
                            <IconMail className="size-4" aria-hidden />
                            Invitaciones
                        </Link>
                    )
                }
            />
            <ListFilters action={membersPath} query={filters.q} placeholder="Nombre o correo">
                <RoleSelect id="filter-role" initial={filters.role} filter />
                <StatusSelect id="filter-status" initial={filters.status} filter />
            </ListFilters>
            {members.data.length ? (
                <Card className="overflow-hidden">
                    <Table stacked aria-label="Miembros de la organización">
                        <thead className="border-b border-line bg-canvas text-xs text-muted">
                            <tr>
                                <th scope="col">Miembro</th>
                                <th scope="col">Rol</th>
                                <th scope="col">Estado</th>
                                {canDeactivate && (
                                    <th scope="col" className="text-right">
                                        Acciones
                                    </th>
                                )}
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line">
                            {members.data.map((member) => (
                                <tr key={member.id}>
                                    <th scope="row" className="font-medium">
                                        <div className="flex items-center gap-3">
                                            <span className="hidden size-9 shrink-0 place-items-center rounded-full bg-primary-soft text-secondary sm:grid">
                                                <IconUser aria-hidden className="size-4" />
                                            </span>
                                            <div>
                                                <p className="wrap-break-word">{member.name}</p>
                                                <p className="mt-0.5 text-xs font-normal wrap-anywhere text-muted">
                                                    {member.email}
                                                </p>
                                            </div>
                                        </div>
                                    </th>
                                    <td data-label="Rol">{roleLabels[member.role]}</td>
                                    <td data-label="Estado">
                                        <StatusBadge active={member.status === 'active'} />
                                    </td>
                                    {canDeactivate && (
                                        <td data-label="Acciones" className="text-right">
                                            <ConfirmDialog
                                                title="Editar membresía"
                                                description={
                                                    'Cambia el rol o el estado de ' +
                                                    member.name +
                                                    ' en esta organización.'
                                                }
                                                trigger={
                                                    <Button
                                                        variant="outline"
                                                        aria-label={'Editar membresía de ' + member.name}
                                                    >
                                                        <IconPencil aria-hidden className="size-4" />
                                                        <span className="hidden md:inline">Editar</span>
                                                    </Button>
                                                }
                                            >
                                                {(close) => (
                                                    <Form
                                                        action={membersPath + '/' + member.id}
                                                        method="patch"
                                                        className="mt-2 grid gap-4"
                                                        onSuccess={close}
                                                    >
                                                        {({ errors, processing }) => (
                                                            <>
                                                                {errors.membership && (
                                                                    <Alert tone="danger">{errors.membership}</Alert>
                                                                )}
                                                                <RoleSelect
                                                                    id={'member-role-' + member.id}
                                                                    initial={member.role}
                                                                    error={errors.role}
                                                                />
                                                                <StatusSelect
                                                                    id={'member-status-' + member.id}
                                                                    initial={member.status}
                                                                    error={errors.status}
                                                                />
                                                                <div className="flex flex-wrap justify-end gap-2">
                                                                    <ConfirmCancel asChild>
                                                                        <Button variant="outline" disabled={processing}>
                                                                            Cancelar
                                                                        </Button>
                                                                    </ConfirmCancel>
                                                                    <Button type="submit" busy={processing}>
                                                                        Guardar membresía
                                                                    </Button>
                                                                </div>
                                                            </>
                                                        )}
                                                    </Form>
                                                )}
                                            </ConfirmDialog>
                                        </td>
                                    )}
                                </tr>
                            ))}
                        </tbody>
                    </Table>
                    <Pagination previous={members.prev_page_url} next={members.next_page_url} />
                </Card>
            ) : (
                <>
                    <EmptyState
                        icon={<IconUsers aria-hidden className="size-6" />}
                        title="No hay miembros que mostrar"
                        description="Ajusta los filtros o vuelve a una página anterior."
                    />
                    <Pagination previous={members.prev_page_url} next={members.next_page_url} />
                </>
            )}
        </>
    );
}
