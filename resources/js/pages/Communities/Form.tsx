import { FormActions, FormFeedback, FormSection } from '../../components/ui/resource';
import { Form } from '@inertiajs/react';
import { TextField } from '../../components/admin-fields';
import { Card, PageHeader } from '../../components/ui/primitives';
import type { Community } from './types';

const sections = [
    {
        title: 'Información general',
        fields: [
            ['name', 'Nombre', 'text', true],
            ['code', 'Referencia', 'text', true],
            ['tax_id', 'NIF', 'text', false],
        ],
    },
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
            <Card className="max-w-5xl">
                <Form action={path} method={community ? 'patch' : 'post'} noValidate>
                    {({ errors, processing }) => (
                        <>
                            <FormFeedback errors={errors} />
                            {sections.map((section) => (
                                <FormSection key={section.title} title={section.title}>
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
                                </FormSection>
                            ))}
                            <FormActions
                                cancel={path}
                                label={community ? 'Guardar cambios' : 'Crear comunidad'}
                                processing={processing}
                            />
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}
