import { Form, Link } from '@inertiajs/react';
import { StatusSelect, TextField } from '../../components/admin-fields';
import { Button, Card, PageHeader } from '../../components/ui/primitives';
import type { OrganizationRecord } from '../../types/administration';

export default function OrganizationForm({ organization }: { organization: OrganizationRecord | null }) {
    const path = organization ? '/admin/organizations/' + organization.id : '/admin/organizations';
    return (
        <>
            <PageHeader title={organization ? 'Editar organización' : 'Nueva organización'} />
            <Card className="max-w-3xl p-5 sm:p-6">
                <Form action={path} method={organization ? 'patch' : 'post'} className="grid gap-5" noValidate>
                    {({ errors, processing }) => (
                        <>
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
                                    organization ? 'Correo de otro titular (opcional)' : 'Correo de la persona titular'
                                }
                                type="email"
                                required={!organization}
                                error={errors.owner_email}
                                aria-describedby="owner-hint"
                            />
                            <p id="owner-hint" className="-mt-3 text-sm text-muted">
                                Usa el correo de una cuenta activa.
                                {organization && ' Los titulares actuales conservarán su rol.'}
                            </p>
                            <div className="flex flex-wrap gap-2">
                                <Button type="submit" busy={processing}>
                                    {organization ? 'Guardar cambios' : 'Crear organización'}
                                </Button>
                                <Link href={path} className="ui-button ui-button-outline">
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
