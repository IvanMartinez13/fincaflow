import { ConfirmedStatus, SectionLinks, RecordStatus } from '../../components/ui/resource';
import { Form, Link } from '@inertiajs/react';
import { Button, Card, Field, PageHeader, Select } from '../../components/ui/primitives';
import { RelatedList, type RelatedDocument } from '../Documents/RelatedList';
const labels: Record<string, string> = {
    open: 'Abierta',
    in_progress: 'En curso',
    pending: 'Pendiente',
    resolved: 'Resuelta',
    closed: 'Cerrada',
    low: 'Baja',
    medium: 'Media',
    high: 'Alta',
    urgent: 'Urgente',
    plumbing: 'Fontanería',
    electricity: 'Electricidad',
    elevator: 'Ascensor',
    maintenance: 'Mantenimiento',
    cleaning: 'Limpieza',
    security: 'Seguridad',
    coexistence: 'Convivencia',
    structural: 'Estructural',
    other: 'Otra',
    created: 'Incidencia creada',
    status_changed: 'Cambio de estado',
    priority_changed: 'Cambio de prioridad',
    assignment_changed: 'Cambio de responsable',
    comment: 'Comentario',
};
export default function Show({ incident, activities, members, canManage, canComment, documents }: any) {
    return (
        <>
            <PageHeader
                title={incident.title}
                description={`${incident.reference} · ${incident.communityName}${incident.propertyReference ? ` · ${incident.propertyReference}` : ''}`}
                actions={
                    canManage && (
                        <Link className="ui-button ui-button-outline" href={`/incidents/${incident.id}/edit`}>
                            Editar
                        </Link>
                    )
                }
            />
            <SectionLinks
                items={[
                    { id: 'resumen', label: 'Información' },
                    { id: 'actividad', label: 'Actividad' },
                    { id: 'documentos', label: 'Documentos' },
                ]}
            />
            <Card id="resumen" className="scroll-mt-24 grid gap-4 p-5 sm:grid-cols-2">
                <div>
                    <span className="text-sm text-muted">Estado</span>
                    <p className="mt-1">
                        <RecordStatus status={incident.status} label={labels[incident.status]} />
                    </p>
                </div>
                <div>
                    <span className="text-sm text-muted">Prioridad</span>
                    <p className="mt-1">
                        <RecordStatus status={incident.priority} label={labels[incident.priority]} />
                    </p>
                </div>
                <div>
                    <span className="text-sm text-muted">Categoría</span>
                    <p>{labels[incident.category]}</p>
                </div>
                <div>
                    <span className="text-sm text-muted">Responsable</span>
                    <p>{incident.assignee ?? 'Sin asignar'}</p>
                </div>
                <div className="sm:col-span-2">
                    <span className="text-sm text-muted">Descripción</span>
                    <p className="whitespace-pre-wrap">{incident.description}</p>
                </div>
                <div>Reportada: {String(incident.reportedAt).slice(0, 16).replace('T', ' ')}</div>
                <div>Fecha límite: {incident.dueDate ?? '—'}</div>
            </Card>
            {canManage && (
                <div className="mt-5 grid gap-4 md:grid-cols-2">
                    <Card className="p-5">
                        <h2 className="mb-3 font-semibold">Actualizar estado</h2>
                        <ConfirmedStatus
                            key={incident.status}
                            action={`/incidents/${incident.id}/status`}
                            current={incident.status}
                            options={[
                                ['open', 'Abierta'],
                                ['in_progress', 'En curso'],
                                ['pending', 'Pendiente'],
                                ['resolved', 'Resuelta'],
                                ['closed', 'Cerrada'],
                            ]}
                        />
                    </Card>
                    <Card className="p-5">
                        <h2 className="mb-3 font-semibold">Cambiar responsable</h2>
                        <Form
                            method="patch"
                            action={`/incidents/${incident.id}/assignment`}
                            className="flex flex-wrap gap-2"
                        >
                            <Select
                                className="max-w-60"
                                aria-label="Nuevo responsable"
                                name="assigned_membership_id"
                                defaultValue={incident.assignedMembershipId ?? ''}
                            >
                                <option value="">Sin asignar</option>
                                {members.map((m: any) => (
                                    <option key={m.id} value={m.id}>
                                        {m.name}
                                    </option>
                                ))}
                            </Select>
                            <button className="ui-button ui-button-outline">Guardar</button>
                        </Form>
                    </Card>
                </div>
            )}
            <Card id="actividad" className="mt-5 scroll-mt-24 p-5">
                <h2 className="mb-4 text-lg font-semibold">Actividad e historial</h2>
                <ol className="border-s border-line">
                    {activities.map((a: any) => (
                        <li
                            key={a.id}
                            className="relative pb-4 pl-5 last:pb-0 before:absolute before:top-2 before:-left-1 before:size-2 before:rounded-full before:bg-primary"
                        >
                            <div className="flex flex-wrap justify-between gap-2">
                                <strong>{labels[a.type] ?? a.type}</strong>
                                <time dateTime={a.createdAt} className="text-sm text-muted">
                                    {String(a.createdAt).slice(0, 16).replace('T', ' ')}
                                </time>
                            </div>
                            <p className="mt-1 text-sm whitespace-pre-wrap wrap-anywhere">
                                {a.body ??
                                    [a.oldValue, a.newValue]
                                        .filter(Boolean)
                                        .map((x) => labels[x] ?? x)
                                        .join(' → ')}
                            </p>
                            <p className="mt-1 text-xs text-muted">{a.userName}</p>
                        </li>
                    ))}
                </ol>
            </Card>
            {canComment && (
                <Card className="mt-5 p-5">
                    <h2 className="mb-3 font-semibold">Añadir comentario</h2>
                    <Form method="post" action={`/incidents/${incident.id}/comments`} className="grid gap-3">
                        {({ errors, processing }) => (
                            <>
                                <Field id="body" label="Comentario" error={errors.body}>
                                    <textarea
                                        id="body"
                                        className="ui-field min-h-24"
                                        name="body"
                                        required
                                        maxLength={4000}
                                        placeholder="Escribe una actualización…"
                                    />
                                </Field>
                                <Button type="submit" busy={processing} className="justify-self-start">
                                    Comentar
                                </Button>
                            </>
                        )}
                    </Form>
                </Card>
            )}
            <RelatedList
                documents={documents as RelatedDocument[]}
                createHref={`/documents/create?incident_id=${incident.id}`}
                canUpload={canComment}
            />
        </>
    );
}
