import {
    ConfirmedStatus,
    FormFeedback,
    recordStatusOptions,
    SectionLinks,
    RecordStatus,
    StatusSummary,
} from '../../components/ui/resource';
import { Form, Link } from '@inertiajs/react';
import { ConfirmCancel, ConfirmDialog } from '../../components/ui/overlays';
import { Button, Card, Field, PageHeader, Table } from '../../components/ui/primitives';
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
            <SectionLinks
                items={[
                    { id: 'resumen', label: 'Información' },
                    { id: 'propietarios', label: 'Titularidades' },
                    { id: 'incidencias', label: 'Incidencias' },
                    { id: 'documentos', label: 'Documentos' },
                ]}
            />
            <Card id="resumen" className="scroll-mt-24 p-5">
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
                            <dd className="wrap-anywhere">
                                {k === 'Estado' ? (
                                    <RecordStatus status={property.status} label={v ?? undefined} />
                                ) : (
                                    v || '—'
                                )}
                            </dd>
                        </div>
                    ))}
                </dl>
            </Card>
            <section id="propietarios" className="mt-5 scroll-mt-24">
                <PageHeader
                    level={2}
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
                <StatusSummary
                    items={[
                        { label: 'Vigente asignado', value: ownershipTotal + ' %' },
                        { label: 'Pendiente de asignar', value: outstanding + ' %' },
                    ]}
                />
                {canManageOwnerships && owners.length > 0 && (
                    <div className="mb-4">
                        <ConfirmDialog
                            title="Cambiar propietarios"
                            description="La operación finaliza las titularidades vigentes e inicia una nueva desde la fecha indicada."
                            trigger={<Button variant="outline">Cambiar propietarios</Button>}
                        >
                            {(close) => (
                                <Form
                                    action={`/properties/${property.id}/ownerships/replace`}
                                    method="post"
                                    onSuccess={close}
                                    className="grid gap-3"
                                >
                                    {({ errors, processing }) => (
                                        <>
                                            <FormFeedback errors={errors} />
                                            <Field
                                                id="replacement-owner"
                                                label="Nuevo propietario"
                                                error={errors.owner_id}
                                            >
                                                <select
                                                    id="replacement-owner"
                                                    className="ui-field"
                                                    name="owner_id"
                                                    required
                                                >
                                                    {owners.map((owner) => (
                                                        <option key={owner.id} value={owner.id}>
                                                            {owner.name}
                                                        </option>
                                                    ))}
                                                </select>
                                            </Field>
                                            <Field
                                                id="replacement-percentage"
                                                label="Porcentaje"
                                                error={errors.ownership_percentage}
                                            >
                                                <input
                                                    id="replacement-percentage"
                                                    className="ui-field"
                                                    name="ownership_percentage"
                                                    type="number"
                                                    min="0.00001"
                                                    max="100"
                                                    step="0.00001"
                                                    required
                                                />
                                            </Field>
                                            <Field
                                                id="replacement-start"
                                                label="Inicio (incluido)"
                                                error={errors.start_date}
                                            >
                                                <input
                                                    id="replacement-start"
                                                    className="ui-field"
                                                    name="start_date"
                                                    type="date"
                                                    min={today}
                                                    defaultValue={today}
                                                    required
                                                />
                                            </Field>
                                            <label className="flex items-center gap-2 text-sm">
                                                <input name="is_primary_contact" type="checkbox" value="true" />{' '}
                                                Contacto principal
                                            </label>
                                            <div className="mt-2 flex flex-wrap justify-end gap-2">
                                                <ConfirmCancel asChild>
                                                    <Button variant="outline" disabled={processing}>
                                                        Cancelar
                                                    </Button>
                                                </ConfirmCancel>
                                                <Button type="submit" busy={processing}>
                                                    Confirmar cambio
                                                </Button>
                                            </div>
                                        </>
                                    )}
                                </Form>
                            )}
                        </ConfirmDialog>
                    </div>
                )}
                {ownerships.length ? (
                    <Card className="overflow-x-auto">
                        <Table stacked aria-label="Titularidades">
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
                                        <th scope="row">
                                            <Link className="text-link" href={`/owners/${ownership.ownerId}`}>
                                                {ownership.ownerName}
                                            </Link>
                                        </th>
                                        <td data-label="Porcentaje">{ownership.ownershipPercentage} %</td>
                                        <td data-label="Vigencia">
                                            <div>
                                                <RecordStatus
                                                    status={
                                                        ownership.future
                                                            ? 'future'
                                                            : ownership.current
                                                              ? 'current'
                                                              : 'historical'
                                                    }
                                                    label={
                                                        ownership.future
                                                            ? 'Futura'
                                                            : ownership.current
                                                              ? 'Vigente'
                                                              : 'Histórica'
                                                    }
                                                />
                                                <p className="mt-1 text-xs text-muted">
                                                    {ownership.startDate} – {ownership.endDate ?? 'Sin fecha de fin'}
                                                </p>
                                            </div>
                                        </td>
                                        <td data-label="Contacto">
                                            {ownership.primaryContact
                                                ? ownership.current
                                                    ? 'Principal'
                                                    : ownership.future
                                                      ? 'Principal futura'
                                                      : '—'
                                                : '—'}
                                        </td>
                                        <td data-label="Acciones">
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
                                                        <ConfirmDialog
                                                            title="Finalizar titularidad"
                                                            description={`La titularidad de ${ownership.ownerName} pasará al histórico a partir de la fecha elegida.`}
                                                            trigger={<Button variant="outline">Finalizar</Button>}
                                                        >
                                                            {(close) => (
                                                                <Form
                                                                    action={`/properties/${property.id}/ownerships/${ownership.id}/end`}
                                                                    method="patch"
                                                                    onSuccess={close}
                                                                    className="grid gap-3"
                                                                >
                                                                    {({ errors, processing }) => (
                                                                        <>
                                                                            <FormFeedback errors={errors} />
                                                                            <Field
                                                                                id="ownership-end"
                                                                                label="Fecha de finalización"
                                                                                error={errors.end_date}
                                                                            >
                                                                                <input
                                                                                    id="ownership-end"
                                                                                    className="ui-field"
                                                                                    name="end_date"
                                                                                    type="date"
                                                                                    min={ownership.startDate}
                                                                                    defaultValue={tomorrow}
                                                                                    required
                                                                                />
                                                                            </Field>
                                                                            <div className="flex flex-wrap justify-end gap-2">
                                                                                <ConfirmCancel asChild>
                                                                                    <Button
                                                                                        variant="outline"
                                                                                        disabled={processing}
                                                                                    >
                                                                                        Cancelar
                                                                                    </Button>
                                                                                </ConfirmCancel>
                                                                                <Button type="submit" busy={processing}>
                                                                                    Finalizar titularidad
                                                                                </Button>
                                                                            </div>
                                                                        </>
                                                                    )}
                                                                </Form>
                                                            )}
                                                        </ConfirmDialog>
                                                    )}
                                                </div>
                                            )}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </Table>
                    </Card>
                ) : (
                    <Card className="p-5 text-sm text-muted">No hay titularidades registradas.</Card>
                )}
            </section>
            <Card id="incidencias" className="mt-5 scroll-mt-24 overflow-hidden">
                <div className="flex flex-wrap items-center justify-between gap-3 p-5">
                    <div>
                        <h2 className="text-lg font-semibold">Incidencias del inmueble</h2>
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
                    <ConfirmedStatus
                        key={property.status}
                        action={`/properties/${property.id}/status`}
                        current={property.status}
                        options={recordStatusOptions}
                    />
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
