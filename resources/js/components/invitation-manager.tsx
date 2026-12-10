import { Form, Link } from '@inertiajs/react';
import { IconMail } from '@tabler/icons-react';
import { type InvitationRecord, type Paginated, formatDate } from '../types/administration';
import { roleLabels } from '../types/organization';
import { RoleSelect, TextField } from './admin-fields';
import { ConfirmCancel, ConfirmDialog } from './ui/overlays';
import { Badge, Button, Card, EmptyState, PageHeader, Pagination, Table } from './ui/primitives';

const states = {
    pending: { label: 'Pendiente', tone: 'info' },
    accepted: { label: 'Aceptada', tone: 'success' },
    cancelled: { label: 'Cancelada', tone: 'neutral' },
    expired: { label: 'Caducada', tone: 'warning' },
} as const;

export default function InvitationManager({
    path,
    invitations,
    organization,
    owner,
}: {
    path: string;
    invitations: Paginated<InvitationRecord>;
    organization?: { name: string; slug: string };
    owner?: boolean;
}) {
    return (
        <>
            <PageHeader
                title="Invitaciones"
                description={organization?.name ?? 'Invita a personas a crear una cuenta en FincaFlow.'}
                actions={
                    <Link
                        href={
                            organization
                                ? '/organizations/' + encodeURIComponent(organization.slug) + '/members'
                                : '/admin/users'
                        }
                        className="ui-button ui-button-outline"
                    >
                        {organization ? 'Volver al equipo' : 'Ver usuarios'}
                    </Link>
                }
            />
            <Card className="mb-5 p-5">
                <h2 className="mb-4 font-semibold">Nueva invitación</h2>
                <Form
                    action={path}
                    method="post"
                    className="flex flex-wrap items-end gap-3"
                    resetOnSuccess={['email']}
                    noValidate
                >
                    {({ errors, processing }) => (
                        <>
                            <div className="min-w-52 flex-1">
                                <TextField
                                    name="email"
                                    label="Correo electrónico"
                                    type="email"
                                    error={errors.email}
                                    required
                                />
                            </div>
                            {organization && (
                                <div className="min-w-40">
                                    <RoleSelect id="invite-role" all={owner} error={errors.role} />
                                </div>
                            )}
                            <Button type="submit" busy={processing}>
                                <IconMail className="size-4" aria-hidden />
                                Enviar invitación
                            </Button>
                        </>
                    )}
                </Form>
            </Card>
            {invitations.data.length ? (
                <Card className="overflow-hidden">
                    <Table aria-label="Invitaciones enviadas">
                        <thead className="border-b border-line bg-canvas text-xs text-muted">
                            <tr>
                                <th scope="col">Correo</th>
                                {organization && <th scope="col">Rol</th>}
                                <th scope="col">Estado</th>
                                <th scope="col">Caducidad</th>
                                <th scope="col">Acciones</th>
                            </tr>
                        </thead>
                        <tbody className="divide-y divide-line">
                            {invitations.data.map((invitation) => {
                                const state = states[invitation.status];
                                const action = path + '/' + invitation.id;
                                return (
                                    <tr key={invitation.id}>
                                        <th scope="row" className="wrap-anywhere">
                                            {invitation.email}
                                        </th>
                                        {organization && <td>{invitation.role && roleLabels[invitation.role]}</td>}
                                        <td>
                                            <Badge tone={state.tone}>{state.label}</Badge>
                                        </td>
                                        <td>{formatDate(invitation.expiresAt)}</td>
                                        <td>
                                            {(invitation.status === 'pending' || invitation.status === 'expired') && (
                                                <div className="flex flex-wrap gap-2">
                                                    <Form action={action + '/resends'} method="post">
                                                        {({ processing }) => (
                                                            <Button
                                                                type="submit"
                                                                variant="outline"
                                                                busy={processing}
                                                                aria-label={
                                                                    'Reenviar la invitación a ' + invitation.email
                                                                }
                                                            >
                                                                Reenviar
                                                            </Button>
                                                        )}
                                                    </Form>
                                                    <ConfirmDialog
                                                        title="Cancelar invitación"
                                                        description={
                                                            'El enlace de invitación para ' +
                                                            invitation.email +
                                                            ' dejará de funcionar.'
                                                        }
                                                        trigger={
                                                            <Button
                                                                variant="outline"
                                                                aria-label={
                                                                    'Cancelar la invitación a ' + invitation.email
                                                                }
                                                            >
                                                                Cancelar
                                                            </Button>
                                                        }
                                                    >
                                                        {(close) => (
                                                            <Form
                                                                action={action}
                                                                method="delete"
                                                                onSuccess={close}
                                                                className="mt-2 flex flex-wrap justify-end gap-2"
                                                            >
                                                                {({ processing }) => (
                                                                    <>
                                                                        <ConfirmCancel asChild>
                                                                            <Button
                                                                                variant="outline"
                                                                                disabled={processing}
                                                                            >
                                                                                Volver
                                                                            </Button>
                                                                        </ConfirmCancel>
                                                                        <Button
                                                                            type="submit"
                                                                            variant="danger"
                                                                            busy={processing}
                                                                        >
                                                                            Cancelar invitación
                                                                        </Button>
                                                                    </>
                                                                )}
                                                            </Form>
                                                        )}
                                                    </ConfirmDialog>
                                                </div>
                                            )}
                                        </td>
                                    </tr>
                                );
                            })}
                        </tbody>
                    </Table>
                </Card>
            ) : (
                <EmptyState
                    icon={<IconMail aria-hidden className="size-6" />}
                    title="Sin invitaciones que mostrar"
                    description="Las invitaciones enviadas aparecerán aquí."
                />
            )}
            <Pagination previous={invitations.prev_page_url} next={invitations.next_page_url} />
        </>
    );
}
