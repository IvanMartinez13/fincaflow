import { Form, Link } from '@inertiajs/react';
import { TextField } from '../../components/admin-fields';
import { Button, Card, Field, PageHeader, Select } from '../../components/ui/primitives';
import type { Property } from './types';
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
            <Card className="max-w-3xl p-5">
                <Form action={path} method={property ? 'patch' : 'post'} className="grid gap-6" noValidate>
                    {({ errors, processing }) => (
                        <>
                            <section>
                                <h2 className="mb-4 text-lg font-semibold">Información general</h2>
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <Field id="community_id" label="Comunidad">
                                        <Select
                                            id="community_id"
                                            name="community_id"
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
                                    <Field id="property_type" label="Tipo">
                                        <Select
                                            id="property_type"
                                            name="property_type"
                                            defaultValue={property?.property_type ?? 'residential'}
                                        >
                                            {[
                                                ['residential', 'Residencial'],
                                                ['commercial', 'Comercial'],
                                                ['garage', 'Garaje'],
                                                ['storage', 'Trastero'],
                                                ['office', 'Oficina'],
                                                ['other', 'Otro'],
                                            ].map(([v, l]) => (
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
                                            required
                                            defaultValue={property?.[name] ?? ''}
                                            error={errors[name]}
                                        />
                                    ))}
                                </div>
                            </section>
                            {[
                                ['Ubicación', fields.slice(1, 6)],
                                ['Datos catastrales', fields.slice(6, 7)],
                                ['Superficies y coeficiente', fields.slice(7, 10)],
                                ['Observaciones', fields.slice(10)],
                            ].map(([title, items]) => (
                                <section key={title as string}>
                                    <h2 className="mb-4 text-lg font-semibold">{title as string}</h2>
                                    <div className="grid gap-4 sm:grid-cols-2">
                                        {(items as (typeof fields)[number][]).map(([name, label, type]) => (
                                            <TextField
                                                key={name}
                                                name={name}
                                                label={label}
                                                type={type}
                                                defaultValue={property?.[name] ?? ''}
                                                error={errors[name]}
                                            />
                                        ))}
                                    </div>
                                </section>
                            ))}
                            <div className="flex gap-2">
                                <Button type="submit" busy={processing}>
                                    Guardar
                                </Button>
                                <Link className="ui-button ui-button-outline" href={path}>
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
