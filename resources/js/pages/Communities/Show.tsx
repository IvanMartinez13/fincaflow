import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';
import { ConfirmCancel, ConfirmDialog } from '../../components/ui/overlays';
import { Button, Card, PageHeader } from '../../components/ui/primitives';
import type { Community } from './types';
import { RelatedList, type RelatedDocument } from '../Documents/RelatedList';

export default function Show({
    community,
    canEdit,
    canManage,
    members,
    properties,
    propertyCounts,
    communityOwners,
    incidents,
    incidentCounts,
    canCreateIncident,
    documents,
}: {
    community: Community;
    canEdit: boolean;
    canManage: boolean;
    members: { id: string; name: string; assigned: boolean }[];
    properties: {
        data: { id: string; reference: string; property_type: string; name: string | null; status: string }[];
        next_page_url: string | null;
        prev_page_url: string | null;
    };
    propertyCounts: Record<string, number>;
    communityOwners: {
        id: string;
        name: string;
        properties: {
            id: string;
            name: string | null;
            reference: string;
            ownershipPercentage: string;
            current: boolean;
        }[];
    }[];
    incidents: {
        data: { id: string; reference: string; title: string; priority: string; status: string; reported_at: string }[];
        next_page_url: string | null;
        prev_page_url: string | null;
    };
    incidentCounts: { total: number; open: number };
    canCreateIncident: boolean;
    documents: RelatedDocument[];
}) {
    const [status, setStatus] = useState(community.status);
    const incidentLabels: Record<string, string> = {
        open: 'Abierta',
        in_progress: 'En curso',
        pending: 'Pendiente',
        resolved: 'Resuelta',
        closed: 'Cerrada',
        low: 'Baja',
        medium: 'Media',
        high: 'Alta',
        urgent: 'Urgente',
    };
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
                <a className="text-link" href="#inmuebles">
                    Inmuebles
                </a>
                <a className="text-link" href="#propietarios">
                    Propietarios
                </a>
                <a className="text-link" href="#incidencias">
                    Incidencias
                </a>
                <a className="text-link" href="#documentos">
                    Documentos
                </a>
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
            <Card id="incidencias" className="mt-5 scroll-mt-24 overflow-hidden">
                <div className="flex flex-wrap items-center justify-between gap-3 p-5">
                    <div>
                        <h2 className="text-lg font-semibold">Incidencias</h2>
                        <p className="text-sm text-muted">
                            {incidentCounts.total} en total · {incidentCounts.open} abiertas
                        </p>
                    </div>
                    {canCreateIncident && (
                        <Link
                            className="ui-button ui-button-primary"
                            href={`/incidents/create?community_id=${community.id}`}
                        >
                            Nueva incidencia
                        </Link>
                    )}
                </div>
                {incidents.data.length ? (
                    <div className="divide-y divide-line">
                        {incidents.data.map((incident) => (
                            <Link
                                key={incident.id}
                                href={`/incidents/${incident.id}`}
                                className="flex flex-wrap items-center justify-between gap-3 px-5 py-3 hover:bg-canvas"
                            >
                                <span>
                                    <strong>{incident.reference}</strong> · {incident.title}
                                </span>
                                <span className="text-sm text-muted">
                                    {incidentLabels[incident.status] ?? incident.status} ·{' '}
                                    {incidentLabels[incident.priority] ?? incident.priority}
                                </span>
                            </Link>
                        ))}
                    </div>
                ) : (
                    <p className="px-5 pb-5 text-sm text-muted">No hay incidencias registradas en esta comunidad.</p>
                )}
                <div className="flex justify-between p-4">
                    {incidents.prev_page_url && (
                        <Link className="text-link" href={incidents.prev_page_url}>
                            Anterior
                        </Link>
                    )}
                    {incidents.next_page_url && (
                        <Link className="text-link" href={incidents.next_page_url}>
                            Siguiente
                        </Link>
                    )}
                </div>
            </Card>
            <Card id="inmuebles" className="mt-5 overflow-hidden scroll-mt-24">
                <div className="flex flex-wrap items-center justify-between gap-3 p-5">
                    <div>
                        <h2 className="text-lg font-semibold">Inmuebles</h2>
                        <p className="text-sm text-muted">
                            {propertyCounts.total} en total · {propertyCounts.active} activos ·{' '}
                            {propertyCounts.inactive} inactivos · {propertyCounts.archived} archivados
                        </p>
                    </div>
                    {canManage && (
                        <Link
                            className="ui-button ui-button-primary"
                            href={`/properties/create?community_id=${community.id}`}
                        >
                            Nuevo inmueble
                        </Link>
                    )}
                </div>
                {properties.data.length ? (
                    <div className="divide-y divide-line">
                        {properties.data.map((property) => (
                            <Link
                                key={property.id}
                                href={`/properties/${property.id}`}
                                className="flex items-center justify-between gap-3 px-5 py-3 hover:bg-canvas"
                            >
                                <span>
                                    {property.name || property.reference}{' '}
                                    <span className="text-muted">· {property.reference}</span>
                                </span>
                                <span className="text-sm text-muted">{property.status}</span>
                            </Link>
                        ))}
                    </div>
                ) : (
                    <p className="px-5 pb-5 text-sm text-muted">Todavía no hay inmuebles en esta comunidad.</p>
                )}
                {(properties.prev_page_url || properties.next_page_url) && (
                    <nav
                        aria-label="Paginación de inmuebles"
                        className="flex justify-end gap-2 border-t border-line p-4"
                    >
                        {properties.prev_page_url && (
                            <Link className="ui-button ui-button-outline" href={properties.prev_page_url}>
                                Anterior
                            </Link>
                        )}
                        {properties.next_page_url && (
                            <Link className="ui-button ui-button-outline" href={properties.next_page_url}>
                                Siguiente
                            </Link>
                        )}
                    </nav>
                )}
            </Card>
            <Card id="propietarios" className="mt-5 overflow-hidden scroll-mt-24">
                <div className="p-5">
                    <h2 className="text-lg font-semibold">Propietarios relacionados</h2>
                    <p className="text-sm text-muted">Cada propietario aparece una sola vez.</p>
                </div>
                {communityOwners.length ? (
                    communityOwners.map((owner) => (
                        <div className="border-t border-line px-5 py-4" key={owner.id}>
                            <Link className="font-medium text-link" href={`/owners/${owner.id}`}>
                                {owner.name}
                            </Link>
                            <div className="mt-2 flex flex-wrap gap-2">
                                {owner.properties.map((property) => (
                                    <Link
                                        className="rounded-lg border border-line px-3 py-2 text-sm hover:bg-canvas"
                                        href={`/properties/${property.id}`}
                                        key={property.id}
                                    >
                                        {property.name || property.reference} · {property.reference} ·{' '}
                                        {property.ownershipPercentage} % {property.current ? 'vigente' : 'histórico'}
                                    </Link>
                                ))}
                            </div>
                        </div>
                    ))
                ) : (
                    <p className="px-5 pb-5 text-sm text-muted">
                        Todavía no hay propietarios vinculados a los inmuebles de esta comunidad.
                    </p>
                )}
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
            <RelatedList
                documents={documents}
                createHref={`/documents/create?community_id=${community.id}`}
                canUpload={canManage}
            />
        </>
    );
}
