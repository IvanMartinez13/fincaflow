import { FormActions, FormFeedback, FormSection } from '../../components/ui/resource';
import { Form } from '@inertiajs/react';
import { TextField } from '../../components/admin-fields';
import { Card, Field, PageHeader, Select } from '../../components/ui/primitives';
import { type Property, propertyTypes } from './types';
const fields = [
    ['reference', 'Referencia', 'text'],
    ['name', 'Nombre', 'text'],
    ['block', 'Bloque', 'text'],
    ['staircase', 'Escalera', 'text'],
    ['floor', 'Planta', 'text'],
    ['door', 'Puerta', 'text'],
    ['cadastral_reference', 'Referencia catastral', 'text'],
    ['built_area', 'Superficie construida (m²)', 'number'],
    ['usable_area', 'Superficie útil (m²)', 'number'],
    ['participation_coefficient', 'Coeficiente de participación (%)', 'number'],
    ['notes', 'Observaciones', 'text'],
] as const;
export default function FormPage({
    property,
    communities,
    selectedCommunityId,
}: {
    property: Property | null;
    communities: { id: number; name: string }[];
    selectedCommunityId: number | null;
}) {
    const path = property ? `/properties/${property.id}` : '/properties';
    return (
        <>
            <PageHeader title={property ? 'Editar inmueble' : 'Nuevo inmueble'} />
            <Card className="max-w-5xl">
                <Form action={path} method={property ? 'patch' : 'post'} noValidate>
                    {({ errors, processing }) => (
                        <>
                            <FormFeedback errors={errors} />
                            <FormSection title="Información general">
                                <Field id="community_id" error={errors.community_id} label="Comunidad">
                                    <Select
                                        id="community_id"
                                        name="community_id"
                                        aria-invalid={Boolean(errors.community_id)}
                                        aria-describedby={errors.community_id ? 'community_id-error' : undefined}
                                        defaultValue={property?.community_id ?? selectedCommunityId ?? ''}
                                        required
                                    >
                                        {communities.map((c) => (
                                            <option key={c.id} value={c.id}>
                                                {c.name}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field id="property_type" error={errors.property_type} label="Tipo">
                                    <Select
                                        id="property_type"
                                        name="property_type"
                                        aria-invalid={Boolean(errors.property_type)}
                                        aria-describedby={errors.property_type ? 'property_type-error' : undefined}
                                        defaultValue={property?.property_type ?? 'residential'}
                                    >
                                        {Object.entries(propertyTypes).map(([v, l]) => (
                                            <option key={v} value={v}>
                                                {l}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                {fields.slice(0, 1).map(([name, label, type]) => (
                                    <TextField
                                        key={name}
                                        name={name}
                                        label={label}
                                        type={type}
                                        step={type === 'number' ? 'any' : undefined}
                                        required
                                        defaultValue={property?.[name] ?? ''}
                                        error={errors[name]}
                                    />
                                ))}
                            </FormSection>
                            {[
                                ['Ubicación', fields.slice(1, 6)],
                                ['Datos catastrales', fields.slice(6, 7)],
                                ['Superficies y coeficiente', fields.slice(7, 10)],
                                ['Observaciones', fields.slice(10)],
                            ].map(([title, items]) => (
                                <FormSection key={title as string} title={title as string}>
                                    {(items as (typeof fields)[number][]).map(([name, label, type]) => (
                                        <TextField
                                            key={name}
                                            name={name}
                                            label={label}
                                            type={type}
                                            step={type === 'number' ? 'any' : undefined}
                                            defaultValue={property?.[name] ?? ''}
                                            error={errors[name]}
                                        />
                                    ))}
                                </FormSection>
                            ))}
                            <FormActions
                                cancel={path}
                                label={property ? 'Guardar cambios' : 'Crear inmueble'}
                                processing={processing}
                            />
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}
