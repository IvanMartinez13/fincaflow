import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';
import { ConfirmCancel, ConfirmDialog } from '../../components/ui/overlays';
import { Button, Card, PageHeader } from '../../components/ui/primitives';
import type { Community } from './types';

export default function Show({
    community,
    canEdit,
    canManage,
    members,
}: {
    community: Community;
    canEdit: boolean;
    canManage: boolean;
    members: { id: string; name: string; assigned: boolean }[];
}) {
    const [status, setStatus] = useState(community.status);
    return (
        <>
            <PageHeader
                title={community.name}
                description={community.code}
                actions={
                    canEdit && (
                        <Link className="ui-button ui-button-primary" href={'/communities/' + community.id + '/edit'}>
                            Editar
                        </Link>
                    )
                }
            />
            <nav aria-label="Secciones de la comunidad" className="mb-5 flex flex-wrap gap-4 text-sm">
                <span>Información general</span>
                {['Inmuebles', 'Propietarios', 'Incidencias', 'Documentos'].map((label) => (
                    <span className="text-muted" key={label}>
                        {label} · Próximamente
                    </span>
                ))}
            </nav>
            <Card className="p-5">
                <dl className="grid gap-4 sm:grid-cols-2">
                    {[
                        [
                            'Estado',
                            community.status === 'active'
                                ? 'Activa'
                                : community.status === 'inactive'
                                  ? 'Inactiva'
                                  : 'Archivada',
                        ],
                        ['NIF', community.tax_id],
                        ['Dirección', community.address],
                        ['Código postal', community.postal_code],
                        ['Municipio', community.city],
                        ['Provincia', community.province],
                        ['País', community.country],
                        ['Correo', community.email],
                        ['Teléfono', community.phone],
                        ['Inicio de administración', community.management_start_date],
                        ['Fin de administración', community.management_end_date],
                        ['Observaciones', community.notes],
                    ].map(([label, value]) => (
                        <div key={label}>
                            <dt className="text-sm text-muted">{label}</dt>
                            <dd>{value || '—'}</dd>
                        </div>
                    ))}
                </dl>
            </Card>
            {canManage && (
                <Card className="mt-5 p-5">
                    <h2 className="mb-4 text-lg font-semibold">Estado</h2>
                    <div className="flex flex-wrap gap-3">
                        <select
                            aria-label="Nuevo estado"
                            value={status}
                            onChange={(event) => setStatus(event.target.value as Community['status'])}
                            className="rounded border border-line p-2"
                        >
                            <option value="active">Activa</option>
                            <option value="inactive">Inactiva</option>
                            <option value="archived">Archivada</option>
                        </select>
                        <ConfirmDialog
                            title="Cambiar estado"
                            description={
                                '¿Quieres cambiar el estado de esta comunidad a ' +
                                (status === 'active' ? 'activa' : status === 'inactive' ? 'inactiva' : 'archivada') +
                                '?'
                            }
                            trigger={<Button variant="outline">Cambiar estado</Button>}
                        >
                            {(close) => (
                                <Form
                                    method="patch"
                                    action={'/communities/' + community.id + '/status'}
                                    onSuccess={close}
                                    className="mt-2 flex flex-wrap justify-end gap-2"
                                >
                                    {({ processing }) => (
                                        <>
                                            <input type="hidden" name="status" value={status} />
                                            <ConfirmCancel asChild>
                                                <Button variant="outline" disabled={processing}>
                                                    Cancelar
                                                </Button>
                                            </ConfirmCancel>
                                            <Button type="submit" busy={processing}>
                                                Confirmar cambio
                                            </Button>
                                        </>
                                    )}
                                </Form>
                            )}
                        </ConfirmDialog>
                    </div>
                </Card>
            )}
            <Card className="mt-5 p-5">
                <h2 className="mb-4 text-lg font-semibold">Trabajadores asignados</h2>
                {members
                    .filter((member) => canManage || member.assigned)
                    .map((member) => (
                        <div
                            key={member.id}
                            className="flex items-center justify-between gap-3 border-t border-line py-3"
                        >
                            <span>{member.name}</span>
                            {canManage &&
                                (member.assigned ? (
                                    <ConfirmDialog
                                        title="Retirar asignación"
                                        description={'¿Quieres retirar a ' + member.name + ' de esta comunidad?'}
                                        trigger={<Button variant="outline">Retirar</Button>}
                                    >
                                        {(close) => (
                                            <Form
                                                action={'/communities/' + community.id + '/members/' + member.id}
                                                method="delete"
                                                onSuccess={close}
                                                className="mt-2 flex flex-wrap justify-end gap-2"
                                            >
                                                {({ processing }) => (
                                                    <>
                                                        <ConfirmCancel asChild>
                                                            <Button variant="outline" disabled={processing}>
                                                                Cancelar
                                                            </Button>
                                                        </ConfirmCancel>
                                                        <Button type="submit" variant="danger" busy={processing}>
                                                            Retirar asignación
                                                        </Button>
                                                    </>
                                                )}
                                            </Form>
                                        )}
                                    </ConfirmDialog>
                                ) : (
                                    <Form
                                        action={'/communities/' + community.id + '/members/' + member.id}
                                        method="post"
                                    >
                                        {({ processing }) => (
                                            <Button type="submit" variant="outline" busy={processing}>
                                                Asignar
                                            </Button>
                                        )}
                                    </Form>
                                ))}
                        </div>
                    ))}
            </Card>
        </>
    );
}
