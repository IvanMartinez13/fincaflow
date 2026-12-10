import { Form, Link } from '@inertiajs/react';
import { Card, PageHeader } from '../../components/ui/primitives';

type Ownership = {
    id: string;
    owner_id: string;
    ownership_percentage: string;
    start_date: string;
    end_date: string | null;
    is_primary_contact: boolean;
    notes: string | null;
};

export default function OwnershipForm({
    property,
    ownership,
    owners,
    today,
}: {
    property: { id: string; name: string | null; reference: string };
    ownership: Ownership | null;
    owners: { id: string; name: string }[];
    today: string;
}) {
    const action = ownership
        ? `/properties/${property.id}/ownerships/${ownership.id}`
        : `/properties/${property.id}/ownerships`;
    return (
        <>
            <PageHeader
                title={ownership ? 'Editar titularidad' : 'Añadir titularidad'}
                description={`${property.name || property.reference} · ${property.reference}`}
            />
            <Card className="max-w-3xl p-5">
                <Form action={action} method={ownership ? 'patch' : 'post'} className="grid gap-5">
                    {({ errors, processing }) => (
                        <>
                            <label className="grid gap-1 text-sm font-medium">
                                Propietario
                                <select
                                    className="min-h-11 rounded-lg border border-line bg-surface px-3"
                                    name="owner_id"
                                    defaultValue={ownership?.owner_id ?? owners[0]?.id ?? ''}
                                    required
                                >
                                    {owners.map((owner) => (
                                        <option key={owner.id} value={owner.id}>
                                            {owner.name}
                                        </option>
                                    ))}
                                </select>
                                {errors.owner_id && <span className="text-sm text-danger">{errors.owner_id}</span>}
                            </label>
                            <label className="grid gap-1 text-sm font-medium">
                                Porcentaje de titularidad
                                <input
                                    className="min-h-11 rounded-lg border border-line bg-surface px-3"
                                    name="ownership_percentage"
                                    type="number"
                                    min="0.00001"
                                    max="100"
                                    step="0.00001"
                                    defaultValue={ownership?.ownership_percentage ?? ''}
                                    required
                                />
                                {errors.ownership_percentage && (
                                    <span className="text-sm text-danger">{errors.ownership_percentage}</span>
                                )}
                            </label>
                            <p className="text-sm text-muted">
                                La titularidad usa intervalos [inicio, fin): el inicio se incluye y la fecha de fin
                                queda excluida.
                            </p>
                            <div className="grid gap-4 sm:grid-cols-2">
                                <label className="grid gap-1 text-sm font-medium">
                                    Inicio de vigencia
                                    <input
                                        className="min-h-11 rounded-lg border border-line bg-surface px-3"
                                        name="start_date"
                                        type="date"
                                        defaultValue={ownership?.start_date ?? today}
                                        required
                                    />
                                    {errors.start_date && (
                                        <span className="text-sm text-danger">{errors.start_date}</span>
                                    )}
                                </label>
                                <label className="grid gap-1 text-sm font-medium">
                                    Fin de vigencia (opcional)
                                    <input
                                        className="min-h-11 rounded-lg border border-line bg-surface px-3"
                                        name="end_date"
                                        type="date"
                                        defaultValue={ownership?.end_date ?? ''}
                                    />
                                    {errors.end_date && <span className="text-sm text-danger">{errors.end_date}</span>}
                                </label>
                            </div>
                            <label className="flex items-center gap-2 text-sm">
                                <input
                                    type="checkbox"
                                    name="is_primary_contact"
                                    value="true"
                                    defaultChecked={ownership?.is_primary_contact ?? false}
                                />
                                Contacto principal
                            </label>
                            <label className="grid gap-1 text-sm font-medium">
                                Observaciones
                                <textarea
                                    className="min-h-24 rounded-lg border border-line bg-surface px-3 py-2"
                                    name="notes"
                                    defaultValue={ownership?.notes ?? ''}
                                />
                            </label>
                            <div className="flex flex-wrap gap-2">
                                <button className="ui-button ui-button-primary" disabled={processing}>
                                    {processing ? 'Guardando…' : 'Guardar titularidad'}
                                </button>
                                <Link className="ui-button ui-button-outline" href={`/properties/${property.id}`}>
                                    Cancelar
                                </Link>
                            </div>
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}
