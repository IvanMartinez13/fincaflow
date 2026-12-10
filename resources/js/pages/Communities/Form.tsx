import { Form, Link } from '@inertiajs/react';
import { TextField } from '../../components/admin-fields';
import { Button, Card, PageHeader } from '../../components/ui/primitives';
import type { Community } from './types';

const sections = [
    {
        title: 'Información general',
        fields: [
            ['name', 'Nombre', 'text', true],
            ['code', 'Referencia', 'text', true],
        ],
    },
    { title: 'Identificación fiscal', fields: [['tax_id', 'NIF', 'text', false]] },
    {
        title: 'Dirección',
        fields: [
            ['address', 'Dirección', 'text', true],
            ['postal_code', 'Código postal', 'text', true],
            ['city', 'Municipio', 'text', true],
            ['province', 'Provincia', 'text', true],
            ['country', 'País', 'text', true],
        ],
    },
    {
        title: 'Datos de contacto',
        fields: [
            ['email', 'Correo electrónico', 'email', false],
            ['phone', 'Teléfono', 'tel', false],
        ],
    },
    {
        title: 'Administración',
        fields: [
            ['management_start_date', 'Inicio', 'date', false],
            ['management_end_date', 'Finalización', 'date', false],
        ],
    },
    { title: 'Observaciones', fields: [['notes', 'Observaciones', 'text', false]] },
] as const;

export default function CommunityForm({ community }: { community: Community | null }) {
    const path = community ? '/communities/' + community.id : '/communities';
    return (
        <>
            <PageHeader title={community ? 'Editar comunidad' : 'Nueva comunidad'} />
            <Card className="max-w-3xl p-5">
                <Form action={path} method={community ? 'patch' : 'post'} className="grid gap-6" noValidate>
                    {({ errors, processing }) => (
                        <>
                            {sections.map((section) => (
                                <section key={section.title}>
                                    <h2 className="mb-4 text-lg font-semibold">{section.title}</h2>
                                    <div className="grid gap-4 sm:grid-cols-2">
                                        {section.fields.map(([name, label, type, required]) => (
                                            <TextField
                                                key={name}
                                                name={name}
                                                label={label}
                                                type={type}
                                                required={required}
                                                defaultValue={community?.[name] ?? (name === 'country' ? 'España' : '')}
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
