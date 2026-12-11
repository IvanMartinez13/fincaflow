import { Form, Link } from '@inertiajs/react';
import { Card, PageHeader } from '../../components/ui/primitives';
import type { Property } from './types';
import { RelatedList, type RelatedDocument } from '../Documents/RelatedList';
export default function Show({
    property,
    canManage,
    canEdit,
    ownerships,
    ownershipTotal,
    outstanding,
    canManageOwnerships,
    owners,
    today,
    incidents,
    documents,
}: {
    property: Property;
    canManage: boolean;
    canEdit: boolean;
    ownerships: {
        id: string;
        ownerId: string;
        ownerName: string;
        ownershipPercentage: string;
        startDate: string;
        endDate: string | null;
        primaryContact: boolean;
        current: boolean;
        future: boolean;
    }[];
    ownershipTotal: string;
    outstanding: string;
    canManageOwnerships: boolean;
    owners: { id: string; name: string }[];
    today: string;
    incidents: {
        data: { id: string; reference: string; title: string; priority: string; status: string }[];
        next_page_url: string | null;
        prev_page_url: string | null;
    };
    documents: RelatedDocument[];
}) {
    const [year, month, day] = today.split('-').map(Number);
    const tomorrow = new Date(Date.UTC(year, month - 1, day + 1)).toISOString().slice(0, 10);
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
    const typeLabels: Record<string, string> = {
        residential: 'Residencial',
        commercial: 'Comercial',
        garage: 'Garaje',
        storage: 'Trastero',
        office: 'Oficina',
        other: 'Otro',
    };
    const statusLabels: Record<string, string> = { active: 'Activo', inactive: 'Inactivo', archived: 'Archivado' };
    return (
        <>
            <PageHeader
                title={property.name || property.reference}
                description={property.reference}
                actions={
                    canEdit && (
                        <Link className="ui-button ui-button-primary" href={`/properties/${property.id}/edit`}>
                            Editar
                        </Link>
                    )
                }
            />
            <Card className="p-5">
                <dl className="grid gap-4 sm:grid-cols-2">
                    {Object.entries({
                        Comunidad: property.community?.name,
                        Tipo: typeLabels[property.property_type] ?? property.property_type,
                        Estado: statusLabels[property.status] ?? property.status,
                        Bloque: property.block,
                        Escalera: property.staircase,
                        Planta: property.floor,
                        Puerta: property.door,
                        'Referencia catastral': property.cadastral_reference,
                        'Superficie construida': property.built_area,
                        'Superficie útil': property.usable_area,
                        'Coeficiente (%)': property.participation_coefficient,
                        Observaciones: property.notes,
                    }).map(([k, v]) => (
                        <div key={k}>
                            <dt className="text-sm text-muted">{k}</dt>
                            <dd>{v || '—'}</dd>
                        </div>
                    ))}
                </dl>
            </Card>
            <section id="propietarios" className="mt-5 scroll-mt-24">
                <PageHeader
                    title="Titularidades"
                    description="Porcentaje de titularidad independiente del coeficiente de participación de la comunidad."
                    actions={
                        canManageOwnerships && (
                            <Link
                                className="ui-button ui-button-primary"
                                href={`/properties/${property.id}/ownerships/create`}
                            >
                                Añadir titularidad
                            </Link>
                        )
                    }
                />
                <div className="mb-4 grid gap-3 sm:grid-cols-2">
                    <Card className="p-4">
                        <p className="text-sm text-muted">Porcentaje vigente asignado</p>
                        <p className="mt-1 text-2xl font-semibold">{ownershipTotal} %</p>
                    </Card>
                    <Card className="p-4">
                        <p className="text-sm text-muted">Pendiente de asignar</p>
                        <p className="mt-1 text-2xl font-semibold">{outstanding} %</p>
                    </Card>
                </div>
                {canManageOwnerships && owners.length > 0 && (
                    <Card className="mb-4 p-5">
                        <h2 className="mb-3 text-lg font-semibold">Cambiar propietarios</h2>
                        <p className="mb-4 text-sm text-muted">
                            Finaliza todas las titularidades vigentes e inicia una nueva dentro de una única operación.
                        </p>
                        <Form
                            action={`/properties/${property.id}/ownerships/replace`}
                            method="post"
                            className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4"
                        >
                            <label className="grid gap-1 text-sm font-medium">
                                Nuevo propietario
                                <select
                                    className="min-h-11 rounded-lg border border-line bg-surface px-3"
                                    name="owner_id"
                                    required
                                >
                                    {owners.map((owner) => (
                                        <option key={owner.id} value={owner.id}>
                                            {owner.name}
                                        </option>
                                    ))}
                                </select>
                            </label>
                            <label className="grid gap-1 text-sm font-medium">
                                Porcentaje
                                <input
                                    className="min-h-11 rounded-lg border border-line bg-surface px-3"
                                    name="ownership_percentage"
                                    type="number"
                                    min="0.00001"
                                    max="100"
                                    step="0.00001"
                                    required
                                />
                            </label>
                            <label className="grid gap-1 text-sm font-medium">
                                Inicio (incluido)
                                <input
                                    className="min-h-11 rounded-lg border border-line bg-surface px-3"
                                    name="start_date"
                                    type="date"
                                    min={today}
                                    defaultValue={today}
                                    required
                                />
                            </label>
                            <label className="flex min-h-11 items-center gap-2 self-end pb-2 text-sm">
                                <input name="is_primary_contact" type="checkbox" value="true" /> Contacto principal
                            </label>
                            <button className="ui-button ui-button-outline sm:col-span-2 lg:col-span-4">
                                Confirmar cambio de propietarios
                            </button>
                        </Form>
                    </Card>
                )}
                {ownerships.length ? (
                    <Card className="overflow-x-auto">
                        <table className="w-full min-w-[720px] text-left text-sm">
                            <thead>
                                <tr>
                                    <th>Propietario</th>
                                    <th>Porcentaje</th>
                                    <th>Vigencia</th>
                                    <th>Contacto</th>
                                    <th>Acciones</th>
                                </tr>
                            </thead>
                            <tbody>
                                {ownerships.map((ownership) => (
                                    <tr key={ownership.id} className="border-t border-line">
                                        <th className="py-3">
                                            <Link className="text-link" href={`/owners/${ownership.ownerId}`}>
                                                {ownership.ownerName}
                                            </Link>
                                        </th>
                                        <td>{ownership.ownershipPercentage} %</td>
                                        <td>
                                            {ownership.future ? 'Futura' : ownership.current ? 'Vigente' : 'Histórica'}{' '}
                                            · {ownership.startDate} – {ownership.endDate ?? 'Sin fecha de fin'}
                                        </td>
                                        <td>
                                            {ownership.primaryContact
                                                ? ownership.current
                                                    ? 'Principal'
                                                    : ownership.future
                                                      ? 'Principal futura'
                                                      : '—'
                                                : '—'}
                                        </td>
                                        <td>
                                            {canManageOwnerships && (
                                                <div className="flex flex-wrap gap-2">
                                                    <Link
                                                        className="ui-button ui-button-outline"
                                                        href={`/properties/${property.id}/ownerships/${ownership.id}/edit`}
                                                    >
                                                        Editar
                                                    </Link>
                                                    {(ownership.current || ownership.future) && (
                                                        <Form
                                                            action={`/properties/${property.id}/ownerships/${ownership.id}/primary`}
                                                            method="patch"
                                                        >
                                                            <input
                                                                type="hidden"
                                                                name="is_primary_contact"
                                                                value={ownership.primaryContact ? 'false' : 'true'}
                                                            />
                                                            <button className="ui-button ui-button-outline">
                                                                {ownership.primaryContact
                                                                    ? 'Quitar contacto principal'
                                                                    : 'Hacer contacto principal'}
                                                            </button>
                                                        </Form>
                                                    )}
                                                    {ownership.current && (
                                                        <Form
                                                            action={`/properties/${property.id}/ownerships/${ownership.id}/end`}
                                                            method="patch"
                                                            className="flex gap-2"
                                                        >
                                                            <input
                                                                className="min-h-10 rounded border border-line px-2"
                                                                name="end_date"
                                                                type="date"
                                                                min={ownership.startDate}
                                                                defaultValue={tomorrow}
                                                                required
                                                                aria-label="Fecha de finalización"
                                                            />
                                                            <button className="ui-button ui-button-outline">
                                                                Finalizar
                                                            </button>
                                                        </Form>
                                                    )}
                                                </div>
                                            )}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </Card>
                ) : (
                    <Card className="p-5 text-sm text-muted">No hay titularidades registradas.</Card>
                )}
            </section>
            <Card className="mt-5 overflow-hidden">
                <div className="flex flex-wrap items-center justify-between gap-3 p-5">
                    <div>
                        <h2 className="text-lg font-semibold">Incidencias del inmueble</h2>
                        <p className="text-sm text-muted">Incidencias vinculadas a este inmueble</p>
                    </div>
                    <Link
                        className="ui-button ui-button-primary"
                        href={`/incidents/create?community_id=${property.community_id}&property_id=${property.id}`}
                    >
                        Nueva incidencia
                    </Link>
                </div>
                {incidents.data.length ? (
                    <div className="divide-y divide-line">
                        {incidents.data.map((i) => (
                            <Link
                                key={i.id}
                                href={`/incidents/${i.id}`}
                                className="flex flex-wrap justify-between gap-3 px-5 py-3"
                            >
                                <span>
                                    <strong>{i.reference}</strong> · {i.title}
                                </span>
                                <span className="text-sm text-muted">
                                    {incidentLabels[i.status] ?? i.status} · {incidentLabels[i.priority] ?? i.priority}
                                </span>
                            </Link>
                        ))}
                    </div>
                ) : (
                    <p className="px-5 pb-5 text-sm text-muted">No hay incidencias para este inmueble.</p>
                )}
            </Card>
            {canManage && (
                <Card className="mt-5 p-5">
                    <h2 className="mb-3 font-semibold">Estado</h2>
                    <Form method="patch" action={`/properties/${property.id}/status`} className="flex gap-3">
                        <select className="rounded border p-2" name="status" defaultValue={property.status}>
                            <option value="active">Activo</option>
                            <option value="inactive">Inactivo</option>
                            <option value="archived">Archivado</option>
                        </select>
                        <button className="ui-button ui-button-outline">Guardar estado</button>
                    </Form>
                </Card>
            )}
            <RelatedList
                documents={documents}
                createHref={`/documents/create?community_id=${property.community_id}&property_id=${property.id}`}
                canUpload={canManage}
            />
        </>
    );
}
