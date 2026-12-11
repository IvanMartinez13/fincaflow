import { Form } from '@inertiajs/react';
import { TextField } from '../../components/admin-fields';
import { Card, Field, PageHeader, Select } from '../../components/ui/primitives';
import { FormActions, FormFeedback, FormSection } from '../../components/ui/resource';

type Option = { id: string; name: string };
type PropertyOption = { id: string; reference: string };
type Incident = {
    id: string;
    reference: string;
    community_id: string;
    property_id: string | null;
    title: string;
    category: string;
    priority: string;
    description: string;
    due_date: string | null;
};

const categories = [
    ['plumbing', 'Fontanería'],
    ['electricity', 'Electricidad'],
    ['elevator', 'Ascensor'],
    ['maintenance', 'Mantenimiento'],
    ['cleaning', 'Limpieza'],
    ['security', 'Seguridad'],
    ['coexistence', 'Convivencia'],
    ['structural', 'Estructural'],
    ['other', 'Otra'],
];
const priorities = [
    ['low', 'Baja'],
    ['medium', 'Media'],
    ['high', 'Alta'],
    ['urgent', 'Urgente'],
];

export default function IncidentForm({
    incident,
    communities,
    properties,
    members,
    selectedCommunityId,
    selectedPropertyId,
    canAssign,
}: {
    incident?: Incident | null;
    communities: Option[];
    properties: PropertyOption[];
    members: Option[];
    selectedCommunityId?: string | null;
    selectedPropertyId?: string | null;
    canAssign: boolean;
}) {
    const path = incident ? `/incidents/${incident.id}` : '/incidents';
    return (
        <>
            <PageHeader title={incident ? `Editar ${incident.reference}` : 'Nueva incidencia'} />
            <Card className="max-w-5xl">
                <Form action={path} method={incident ? 'patch' : 'post'}>
                    {({ errors, processing }) => (
                        <>
                            <FormFeedback errors={errors} />
                            <FormSection title="Información general">
                                <div className="sm:col-span-2">
                                    <TextField
                                        name="title"
                                        label="Título"
                                        required
                                        maxLength={255}
                                        defaultValue={incident?.title}
                                        error={errors.title}
                                    />
                                </div>
                                <Field id="category" label="Categoría" error={errors.category}>
                                    <Select
                                        id="category"
                                        name="category"
                                        required
                                        defaultValue={incident?.category ?? 'maintenance'}
                                    >
                                        {categories.map(([value, label]) => (
                                            <option key={value} value={value}>
                                                {label}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <Field id="priority" label="Prioridad" error={errors.priority}>
                                    <Select
                                        id="priority"
                                        name="priority"
                                        required
                                        defaultValue={incident?.priority ?? 'medium'}
                                    >
                                        {priorities.map(([value, label]) => (
                                            <option key={value} value={value}>
                                                {label}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <div className="sm:col-span-2">
                                    <Field id="description" label="Descripción" error={errors.description}>
                                        <textarea
                                            id="description"
                                            className="ui-field min-h-32"
                                            name="description"
                                            required
                                            maxLength={12000}
                                            defaultValue={incident?.description}
                                        />
                                    </Field>
                                </div>
                            </FormSection>
                            <FormSection title="Ubicación">
                                <Field id="community_id" label="Comunidad" error={errors.community_id}>
                                    <Select
                                        id="community_id"
                                        name="community_id"
                                        required
                                        defaultValue={incident?.community_id ?? selectedCommunityId ?? ''}
                                        disabled={!!incident}
                                    >
                                        <option value="">Selecciona una comunidad</option>
                                        {communities.map(({ id, name }) => (
                                            <option key={id} value={id}>
                                                {name}
                                            </option>
                                        ))}
                                    </Select>
                                    {incident && (
                                        <input type="hidden" name="community_id" value={incident.community_id} />
                                    )}
                                </Field>
                                <Field id="property_id" label="Inmueble (opcional)" error={errors.property_id}>
                                    <Select
                                        id="property_id"
                                        name="property_id"
                                        defaultValue={incident?.property_id ?? selectedPropertyId ?? ''}
                                        disabled={!!incident}
                                    >
                                        <option value="">Sin inmueble asociado</option>
                                        {properties.map(({ id, reference }) => (
                                            <option key={id} value={id}>
                                                {reference}
                                            </option>
                                        ))}
                                    </Select>
                                    {incident && (
                                        <input type="hidden" name="property_id" value={incident.property_id ?? ''} />
                                    )}
                                </Field>
                            </FormSection>
                            <FormSection title="Seguimiento">
                                <TextField
                                    name="due_date"
                                    label="Fecha límite (opcional)"
                                    type="date"
                                    defaultValue={incident?.due_date ?? ''}
                                    error={errors.due_date}
                                />
                                {canAssign && !incident && (
                                    <Field
                                        id="assigned_membership_id"
                                        label="Responsable (opcional)"
                                        error={errors.assigned_membership_id}
                                    >
                                        <Select id="assigned_membership_id" name="assigned_membership_id">
                                            <option value="">Sin asignar</option>
                                            {members.map(({ id, name }) => (
                                                <option key={id} value={id}>
                                                    {name}
                                                </option>
                                            ))}
                                        </Select>
                                    </Field>
                                )}
                            </FormSection>
                            <FormActions
                                cancel={path}
                                label={incident ? 'Guardar cambios' : 'Registrar incidencia'}
                                processing={processing}
                            />
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}
