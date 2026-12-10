import { Form } from '@inertiajs/react';
import { IconUser, IconUserOff, IconUsers } from '@tabler/icons-react';
import { ConfirmCancel, ConfirmDialog } from '../../components/ui/overlays';
import { Alert, Badge, Button, Card, EmptyState, PageHeader, Pagination, Table } from '../../components/ui/primitives';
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
    members: { data: Member[]; prev_page_url: string | null; next_page_url: string | null };
    canDeactivate: boolean;
    errors?: { membership?: string };
}

export default function Members({ organization, members, canDeactivate, errors }: Props) {
    const membersPath = '/organizations/' + encodeURIComponent(organization.slug) + '/members';

    return (
        <>
            <PageHeader title="Equipo" description={organization.name} />
            {errors?.membership && (
                <div className="mb-4">
                    <Alert tone="danger">{errors.membership}</Alert>
                </div>
            )}
            {members.data.length ? (
                <Card className="overflow-hidden">
                    <Table aria-label="Miembros de la organización">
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
                                    <td>{roleLabels[member.role]}</td>
                                    <td>
                                        <Badge tone={member.status === 'active' ? 'success' : 'neutral'}>
                                            {member.status === 'active' ? 'Activa' : 'Inactiva'}
                                        </Badge>
                                    </td>
                                    {canDeactivate && (
                                        <td className="text-right">
                                            {member.status === 'active' && (
                                                <ConfirmDialog
                                                    title="Desactivar membresía"
                                                    description={
                                                        'Si desactivas a ' +
                                                        member.name +
                                                        ', perderá el acceso a esta organización.'
                                                    }
                                                    trigger={
                                                        <Button
                                                            variant="outline"
                                                            aria-label={'Desactivar la membresía de ' + member.name}
                                                            title="Desactivar membresía"
                                                            className="px-2.5 text-danger-ink"
                                                        >
                                                            <IconUserOff aria-hidden className="size-4" />
                                                            <span className="hidden md:inline">Desactivar</span>
                                                        </Button>
                                                    }
                                                >
                                                    {(close) => (
                                                        <Form
                                                            action={membersPath + '/' + member.id + '/deactivation'}
                                                            method="post"
                                                            onSuccess={close}
                                                            onError={close}
                                                            className="mt-2 flex flex-wrap justify-end gap-2"
                                                            options={{ preserveScroll: true }}
                                                        >
                                                            {({ processing }) => (
                                                                <>
                                                                    <ConfirmCancel asChild>
                                                                        <Button variant="outline" disabled={processing}>
                                                                            Cancelar
                                                                        </Button>
                                                                    </ConfirmCancel>
                                                                    <Button
                                                                        type="submit"
                                                                        variant="danger"
                                                                        busy={processing}
                                                                    >
                                                                        {processing ? 'Desactivando…' : 'Desactivar'}
                                                                    </Button>
                                                                </>
                                                            )}
                                                        </Form>
                                                    )}
                                                </ConfirmDialog>
                                            )}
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
                        title="No hay miembros en esta página"
                        description="Vuelve a una página anterior para ver los demás miembros."
                    />
                    <Pagination previous={members.prev_page_url} next={members.next_page_url} />
                </>
            )}
        </>
    );
}
