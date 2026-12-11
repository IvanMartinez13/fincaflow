import { FormActions, FormFeedback, FormSection } from '../../components/ui/resource';
import { Form } from '@inertiajs/react';
import { StatusSelect, TextField } from '../../components/admin-fields';
import { Card, PageHeader } from '../../components/ui/primitives';
import type { OrganizationRecord } from '../../types/administration';

export default function OrganizationForm({ organization }: { organization: OrganizationRecord | null }) {
    const path = organization ? '/admin/organizations/' + organization.id : '/admin/organizations';
    return (
        <>
            <PageHeader title={organization ? 'Editar organización' : 'Nueva organización'} />
            <Card className="max-w-5xl">
                <Form action={path} method={organization ? 'patch' : 'post'} noValidate>
                    {({ errors, processing }) => (
                        <>
                            <FormFeedback errors={errors} />
                            <FormSection title="Datos de la organización">
                                <TextField
                                    name="name"
                                    label="Nombre"
                                    required
                                    defaultValue={organization?.name}
                                    error={errors.name}
                                />
                                <TextField
                                    name="slug"
                                    label="Identificador de URL"
                                    required
                                    defaultValue={organization?.slug}
                                    error={errors.slug}
                                />
                                <StatusSelect id="status" initial={organization?.status} error={errors.status} />
                                <TextField
                                    name="owner_email"
                                    label={
                                        organization
                                            ? 'Correo de otro titular (opcional)'
                                            : 'Correo de la persona titular'
                                    }
                                    type="email"
                                    required={!organization}
                                    error={errors.owner_email}
                                    aria-describedby="owner-hint"
                                />
                                <p id="owner-hint" className="text-sm text-muted sm:col-span-2">
                                    Usa el correo de una cuenta activa.
                                    {organization && ' Los titulares actuales conservarán su rol.'}
                                </p>
                            </FormSection>
                            <FormActions
                                cancel={path}
                                label={organization ? 'Guardar cambios' : 'Crear organización'}
                                processing={processing}
                            />
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}
