import { FormActions, FormFeedback, FormSection } from '../../components/ui/resource';
import { Form } from '@inertiajs/react';
import { Card, PageHeader, Select } from '../../components/ui/primitives';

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
            <Card className="max-w-5xl">
                <Form action={action} method={ownership ? 'patch' : 'post'}>
                    {({ errors, processing }) => (
                        <>
                            <FormFeedback errors={errors} />
                            <FormSection title="Titular y participación">
                                <label className="grid gap-1 text-sm font-medium">
                                    Propietario
                                    <Select
                                        name="owner_id"
                                        defaultValue={ownership?.owner_id ?? owners[0]?.id ?? ''}
                                        required
                                    >
                                        {owners.map((owner) => (
                                            <option key={owner.id} value={owner.id}>
                                                {owner.name}
                                            </option>
                                        ))}
                                    </Select>
                                    {errors.owner_id && <span className="text-sm text-danger">{errors.owner_id}</span>}
                                </label>
                                <label className="grid gap-1 text-sm font-medium">
                                    Porcentaje de titularidad
                                    <input
                                        className="ui-field"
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
                            </FormSection>
                            <FormSection
                                title="Vigencia"
                                description="La fecha de inicio se incluye. La fecha de fin es el primer día sin titularidad."
                            >
                                <label className="grid gap-1 text-sm font-medium">
                                    Inicio de vigencia
                                    <input
                                        className="ui-field"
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
                                        className="ui-field"
                                        name="end_date"
                                        type="date"
                                        defaultValue={ownership?.end_date ?? ''}
                                    />
                                    {errors.end_date && <span className="text-sm text-danger">{errors.end_date}</span>}
                                </label>
                            </FormSection>
                            <FormSection title="Contacto y observaciones">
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
                                        className="ui-field min-h-24"
                                        name="notes"
                                        defaultValue={ownership?.notes ?? ''}
                                    />
                                </label>
                            </FormSection>
                            <FormActions
                                cancel={`/properties/${property.id}`}
                                label="Guardar titularidad"
                                processing={processing}
                            />
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}
