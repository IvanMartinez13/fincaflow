import { useState } from 'react';
import { Form, Link } from '@inertiajs/react';
import { TextField } from '../../components/admin-fields';
import { Button, Card, PageHeader } from '../../components/ui/primitives';
import type { Owner } from './types';
export default function FormPage({ owner }: { owner: Owner | null }) {
    const [type, setType] = useState<Owner['owner_type']>(owner?.owner_type ?? 'individual');
    const path = owner ? `/owners/${owner.id}` : '/owners';
    return (
        <>
            <PageHeader title={owner ? 'Editar propietario' : 'Nuevo propietario'} />
            <Card className="max-w-3xl p-5">
                <Form action={path} method={owner ? 'patch' : 'post'} className="grid gap-6" noValidate>
                    {({ errors, processing }) => (
                        <>
                            <section>
                                <h2 className="mb-4 text-lg font-semibold">Información general</h2>
                                <label className="mb-4 block text-sm font-medium" htmlFor="owner_type">
                                    Tipo de propietario
                                </label>
                                <select
                                    id="owner_type"
                                    name="owner_type"
                                    value={type}
                                    onChange={(e) => setType(e.target.value as Owner['owner_type'])}
                                    className="mb-4 min-h-11 w-full rounded-lg border border-line bg-surface px-3 sm:max-w-sm"
                                >
                                    <option value="individual">Persona física</option>
                                    <option value="company">Persona jurídica</option>
                                </select>
                                <div className="grid gap-4 sm:grid-cols-2">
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
                                </div>
                            </section>
                            <section>
                                <h2 className="mb-4 text-lg font-semibold">Datos de contacto</h2>
                                <div className="grid gap-4 sm:grid-cols-2">
                                    <TextField
                                        name="email"
                                        label="Correo electrónico"
                                        type="email"
                                        defaultValue={owner?.email ?? ''}
                                        error={errors.email}
                                    />
                                    <TextField
                                        name="phone"
                                        label="Teléfono"
                                        type="tel"
                                        defaultValue={owner?.phone ?? ''}
                                    />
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
                                </div>
                            </section>
                            <section>
                                <h2 className="mb-4 text-lg font-semibold">Observaciones</h2>
                                <TextField name="notes" label="Observaciones" defaultValue={owner?.notes ?? ''} />
                            </section>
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
