import { Form } from '@inertiajs/react';
import { TextField } from '../../components/admin-fields';
import { FormActions, FormFeedback, FormSection } from '../../components/ui/resource';
import { Card, Field, PageHeader, Select } from '../../components/ui/primitives';

type Option = {
    id: string;
    name?: string;
    reference?: string;
    title?: string;
    communityId?: string;
    propertyId?: string | null;
};
type DocumentInfo = {
    id: string;
    title: string;
    description?: string | null;
    category: string;
    documentDate?: string | null;
    filename: string;
};

export default function DocumentForm({
    document,
    communities,
    properties,
    incidents,
    owners,
    selected,
}: {
    document: DocumentInfo | null;
    communities: Option[];
    properties: Option[];
    incidents: Option[];
    owners: Option[];
    selected: { communityId?: string; propertyId?: string; incidentId?: string; ownerId?: string } | null;
}) {
    const path = document ? `/documents/${document.id}` : '/documents';
    const relations = [
        {
            name: 'community_id',
            label: 'Comunidad',
            empty: 'Documento general',
            value: selected?.communityId,
            options: communities,
        },
        {
            name: 'property_id',
            label: 'Inmueble',
            empty: 'Sin inmueble',
            value: selected?.propertyId,
            options: properties,
        },
        {
            name: 'incident_id',
            label: 'Incidencia',
            empty: 'Sin incidencia',
            value: selected?.incidentId,
            options: incidents,
        },
        { name: 'owner_id', label: 'Propietario', empty: 'Sin propietario', value: selected?.ownerId, options: owners },
    ];

    return (
        <>
            <PageHeader title={document ? 'Editar documento' : 'Subir documento'} description={document?.filename} />
            <Card className="max-w-5xl">
                <Form action={path} method={document ? 'patch' : 'post'} encType="multipart/form-data">
                    {({ errors, processing }) => (
                        <>
                            <FormFeedback errors={errors} />
                            {!document && (
                                <FormSection title="Archivo" description="Máximo 20 MB.">
                                    <div className="sm:col-span-2">
                                        <Field id="file" label="Seleccionar archivo" error={errors.file}>
                                            <input
                                                id="file"
                                                className="ui-field py-2 file:mr-3 file:font-semibold file:text-primary"
                                                type="file"
                                                name="file"
                                                required
                                                accept=".pdf,.jpg,.jpeg,.png,.webp,.docx,.xlsx"
                                                aria-describedby={errors.file ? 'file-help file-error' : 'file-help'}
                                            />
                                            <p id="file-help" className="text-xs text-muted">
                                                PDF, JPG, PNG, WebP, DOCX o XLSX sin macros.
                                            </p>
                                        </Field>
                                    </div>
                                </FormSection>
                            )}
                            <FormSection title="Información del documento">
                                <div className="sm:col-span-2">
                                    <TextField
                                        name="title"
                                        label="Título"
                                        required
                                        maxLength={255}
                                        defaultValue={document?.title}
                                        error={errors.title}
                                    />
                                </div>
                                <Field id="category" label="Categoría" error={errors.category}>
                                    <Select id="category" name="category" defaultValue={document?.category ?? 'other'}>
                                        {categories.map(([value, label]) => (
                                            <option key={value} value={value}>
                                                {label}
                                            </option>
                                        ))}
                                    </Select>
                                </Field>
                                <TextField
                                    type="date"
                                    name="document_date"
                                    label="Fecha del documento"
                                    defaultValue={document?.documentDate ?? ''}
                                    error={errors.document_date}
                                />
                                <div className="sm:col-span-2">
                                    <Field id="description" label="Descripción" error={errors.description}>
                                        <textarea
                                            id="description"
                                            name="description"
                                            className="ui-field min-h-28"
                                            maxLength={12000}
                                            defaultValue={document?.description ?? ''}
                                        />
                                    </Field>
                                </div>
                            </FormSection>
                            {!document && (
                                <FormSection
                                    title="Asociación (opcional)"
                                    description="Vincula el archivo a una ficha para encontrarlo desde ella."
                                >
                                    {relations.map(({ name, label, empty, value, options }) => (
                                        <Field key={name} id={name} label={label} error={errors[name]}>
                                            <Select id={name} name={name} defaultValue={value ?? ''}>
                                                <option value="">{empty}</option>
                                                {options.map((option) => (
                                                    <option key={option.id} value={option.id}>
                                                        {option.title
                                                            ? `${option.reference} · ${option.title}`
                                                            : (option.name ?? option.reference)}
                                                    </option>
                                                ))}
                                            </Select>
                                        </Field>
                                    ))}
                                </FormSection>
                            )}
                            <FormActions
                                cancel={path}
                                label={document ? 'Guardar cambios' : 'Subir documento'}
                                processing={processing}
                            />
                        </>
                    )}
                </Form>
            </Card>
        </>
    );
}

const categories = [
    ['minutes', 'Actas'],
    ['contract', 'Contratos'],
    ['invoice', 'Facturas'],
    ['quotation', 'Presupuestos'],
    ['insurance', 'Seguros'],
    ['certificate', 'Certificados'],
    ['maintenance', 'Mantenimiento'],
    ['photograph', 'Fotografías'],
    ['other', 'Otros'],
];
