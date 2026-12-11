import { FormActions, FormFeedback, FormSection } from '../../components/ui/resource';
import { useState } from 'react';
import { Form } from '@inertiajs/react';
import { TextField } from '../../components/admin-fields';
import { Card, Field, PageHeader, Select } from '../../components/ui/primitives';
import type { Owner } from './types';
export default function FormPage({ owner }: { owner: Owner | null }) {
    const [type, setType] = useState<Owner['owner_type']>(owner?.owner_type ?? 'individual');
    const path = owner ? `/owners/${owner.id}` : '/owners';
    return (
        <>
            <PageHeader title={owner ? 'Editar propietario' : 'Nuevo propietario'} />
            <Card className="max-w-5xl">
                <Form action={path} method={owner ? 'patch' : 'post'} noValidate>
                    {({ errors, processing }) => (
                        <>
                            <FormFeedback errors={errors} />
                            <FormSection title="Información general">
                                <Field id="owner_type" label="Tipo de propietario" error={errors.owner_type}>
                                    <Select
                                        id="owner_type"
                                        name="owner_type"
                                        value={type}
                                        onChange={(event) => setType(event.target.value as Owner['owner_type'])}
                                    >
                                        <option value="individual">Persona física</option>
                                        <option value="company">Persona jurídica</option>
                                    </Select>
                                </Field>
                                <div className="hidden sm:block" />
                                {type === 'individual' ? (
                                    <>
                                        <TextField
                                            name="first_name"
                                            label="Nombre"
                                            required
                                            defaultValue={owner?.first_name ?? ''}
                                            error={errors.first_name}
                                        />
                                        <TextField
                                            name="last_name"
                                            label="Apellidos"
                                            required
                                            defaultValue={owner?.last_name ?? ''}
                                            error={errors.last_name}
                                        />
                                    </>
                                ) : (
                                    <TextField
                                        name="company_name"
                                        label="Razón social"
                                        required
                                        defaultValue={owner?.company_name ?? ''}
                                        error={errors.company_name}
                                    />
                                )}
                                <TextField
                                    name="tax_id"
                                    label="Identificación fiscal"
                                    defaultValue={owner?.tax_id ?? ''}
                                    error={errors.tax_id}
                                />
                            </FormSection>
                            <FormSection title="Datos de contacto">
                                <TextField
                                    name="email"
                                    label="Correo electrónico"
                                    type="email"
                                    defaultValue={owner?.email ?? ''}
                                    error={errors.email}
                                />
                                <TextField name="phone" label="Teléfono" type="tel" defaultValue={owner?.phone ?? ''} />
                                <TextField name="address" label="Dirección" defaultValue={owner?.address ?? ''} />
                                <TextField
                                    name="postal_code"
                                    label="Código postal"
                                    defaultValue={owner?.postal_code ?? ''}
                                />
                                <TextField name="city" label="Municipio" defaultValue={owner?.city ?? ''} />
                                <TextField name="province" label="Provincia" defaultValue={owner?.province ?? ''} />
                                <TextField name="country" label="País" defaultValue={owner?.country ?? 'España'} />
                                <TextField
                                    name="preferred_language"
                                    label="Idioma preferido"
                                    defaultValue={owner?.preferred_language ?? 'es'}
                                />
                            </FormSection>
                            <FormSection title="Observaciones">
                                <TextField name="notes" label="Observaciones" defaultValue={owner?.notes ?? ''} />
                            </FormSection>
                            <FormActions
                                cancel={path}
                                label={owner ? 'Guardar cambios' : 'Crear propietario'}
                                processing={processing}
                            />
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}
