import { Link } from '@inertiajs/react';
import { StatusBadge } from '../../components/admin-fields';
import { Badge, Card, PageHeader, Pagination, Table } from '../../components/ui/primitives';
import { type OrganizationRecord, type Paginated, formatDate } from '../../types/administration';
import { type MembershipRole, type MembershipStatus, roleLabels } from '../../types/organization';

interface Member {
    id: string;
    name: string;
    email: string;
    role: MembershipRole;
    status: MembershipStatus;
    accountActive: boolean;
}

export default function Organization({
    organization,
    members,
}: {
    organization: OrganizationRecord;
    members: Paginated<Member>;
}) {
    return (
        <>
            <PageHeader
                title={organization.name}
                description={organization.slug}
                actions={
                    <Link
                        href={'/admin/organizations/' + organization.id + '/edit'}
                        className="ui-button ui-button-primary"
                    >
                        Editar organización
                    </Link>
                }
            />
            <Card className="mb-5 p-5">
                <dl className="grid gap-4 text-sm sm:grid-cols-3">
                    <div>
                        <dt className="mb-1 text-muted">Estado</dt>
                        <dd>
                            <StatusBadge active={organization.status === 'active'} />
                        </dd>
                    </div>
                    <div>
                        <dt className="mb-1 text-muted">Creación</dt>
                        <dd>{formatDate(organization.createdAt)}</dd>
                    </div>
                    <div>
                        <dt className="mb-1 text-muted">Último cambio</dt>
                        <dd>{formatDate(organization.updatedAt)}</dd>
                    </div>
                </dl>
            </Card>
            <Card className="overflow-hidden">
                <h2 className="px-5 py-4 font-semibold">Miembros y titulares</h2>
                <Table stacked aria-label="Miembros y titulares">
                    <thead className="border-b border-line bg-canvas text-xs text-muted">
                        <tr>
                            <th scope="col">Cuenta</th>
                            <th scope="col">Rol</th>
                            <th scope="col">Membresía</th>
                        </tr>
                    </thead>
                    <tbody className="divide-y divide-line">
                        {members.data.map((member) => (
                            <tr key={member.id}>
                                <th scope="row">
                                    <Link className="text-link" href={'/admin/users/' + member.id}>
                                        {member.name}
                                    </Link>
                                    <span className="block wrap-anywhere text-xs font-normal text-muted">
                                        {member.email}
                                    </span>
                                </th>
                                <td data-label="Rol">
                                    <Badge>{roleLabels[member.role]}</Badge>
                                </td>
                                <td data-label="Membresía">
                                    <StatusBadge active={member.status === 'active' && member.accountActive} />
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </Table>
                {members.data.length === 0 && <p className="p-5 text-sm text-muted">No hay miembros en esta página.</p>}
                <Pagination previous={members.prev_page_url} next={members.next_page_url} />
            </Card>
        </>
    );
}
