import { Form, Link } from '@inertiajs/react';
import { Card, PageHeader, Select } from '../../components/ui/primitives';
export default function IncidentForm({
    incident,
    communities,
    properties,
    members,
    selectedCommunityId,
    selectedPropertyId,
    canAssign,
}: any) {
    const editing = !!incident;
    return (
        <>
            <PageHeader title={editing ? `Editar ${incident.reference}` : 'Nueva incidencia'} />
            <Form
                action={editing ? `/incidents/${incident.id}` : '/incidents'}
                method={editing ? 'patch' : 'post'}
                className="grid gap-5"
            >
                <Card className="grid gap-4 p-5 sm:grid-cols-2">
                    <h2 className="text-lg font-semibold sm:col-span-2">Información general</h2>
                    <label className="grid gap-1 text-sm">
                        Comunidad
                        <Select
                            name="community_id"
                            required
                            defaultValue={incident?.community_id ?? selectedCommunityId ?? ''}
                            disabled={editing}
                        >
                            <option value="">Selecciona una comunidad</option>
                            {communities.map((c: any) => (
                                <option key={c.id} value={c.id}>
                                    {c.name}
                                </option>
                            ))}
                        </Select>
                        {editing && <input type="hidden" name="community_id" value={incident.community_id} />}
                    </label>
                    <label className="grid gap-1 text-sm">
                        Inmueble (opcional)
                        <Select
                            name="property_id"
                            defaultValue={incident?.property_id ?? selectedPropertyId ?? ''}
                            disabled={editing}
                        >
                            <option value="">Sin inmueble asociado</option>
                            {properties.map((p: any) => (
                                <option key={p.id} value={p.id}>
                                    {p.reference}
                                </option>
                            ))}
                        </Select>
                        {editing && <input type="hidden" name="property_id" value={incident.property_id ?? ''} />}
                    </label>
                    <label className="grid gap-1 text-sm">
                        Título
                        <input
                            className="ui-field"
                            name="title"
                            required
                            maxLength={255}
                            defaultValue={incident?.title ?? ''}
                        />
                    </label>
                    <label className="grid gap-1 text-sm">
                        Categoría
                        <Select name="category" required defaultValue={incident?.category ?? 'maintenance'}>
                            {[
                                ['plumbing', 'Fontanería'],
                                ['electricity', 'Electricidad'],
                                ['elevator', 'Ascensor'],
                                ['maintenance', 'Mantenimiento'],
                                ['cleaning', 'Limpieza'],
                                ['security', 'Seguridad'],
                                ['coexistence', 'Convivencia'],
                                ['structural', 'Estructural'],
                                ['other', 'Otra'],
                            ].map(([v, l]) => (
                                <option key={v} value={v}>
                                    {l}
                                </option>
                            ))}
                        </Select>
                    </label>
                    <label className="grid gap-1 text-sm">
                        Prioridad
                        <Select name="priority" required defaultValue={incident?.priority ?? 'medium'}>
                            {[
                                ['low', 'Baja'],
                                ['medium', 'Media'],
                                ['high', 'Alta'],
                                ['urgent', 'Urgente'],
                            ].map(([v, l]) => (
                                <option key={v} value={v}>
                                    {l}
                                </option>
                            ))}
                        </Select>
                    </label>
                    <label className="grid gap-1 text-sm sm:col-span-2">
                        Descripción
                        <textarea
                            className="ui-field min-h-32"
                            name="description"
                            required
                            maxLength={12000}
                            defaultValue={incident?.description ?? ''}
                        />
                    </label>
                    <label className="grid gap-1 text-sm">
                        Fecha límite (opcional)
                        <input
                            className="ui-field"
                            type="date"
                            name="due_date"
                            defaultValue={incident?.due_date ?? ''}
                        />
                    </label>
                    {canAssign && !editing && (
                        <label className="grid gap-1 text-sm">
                            Responsable (opcional)
                            <Select name="assigned_membership_id">
                                <option value="">Sin asignar</option>
                                {members.map((m: any) => (
                                    <option key={m.id} value={m.id}>
                                        {m.name}
                                    </option>
                                ))}
                            </Select>
                        </label>
                    )}
                </Card>
                <div className="flex gap-3">
                    <button className="ui-button ui-button-primary">
                        {editing ? 'Guardar cambios' : 'Registrar incidencia'}
                    </button>
                    <Link
                        className="ui-button ui-button-outline"
                        href={editing ? `/incidents/${incident.id}` : '/incidents'}
                    >
                        Cancelar
                    </Link>
                </div>
            </Form>
        </>
    );
}
