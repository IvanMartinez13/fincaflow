import { Form, Link } from '@inertiajs/react';
import { Card, PageHeader, Select } from '../../components/ui/primitives';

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
    const editing = !!document;
    return (
        <>
            <PageHeader
                title={editing ? 'Editar documento' : 'Subir documento'}
                description={editing ? document.filename : 'El tamaño máximo permitido es 20 MB.'}
            />
            <Form
                action={editing ? `/documents/${document.id}` : '/documents'}
                method={editing ? 'patch' : 'post'}
                encType="multipart/form-data"
                className="grid gap-5"
            >
                {editing ? (
                    <Card className="grid gap-4 p-5 sm:grid-cols-2">
                        <h2 className="text-lg font-semibold sm:col-span-2">Metadatos</h2>
                        <label className="grid gap-1 text-sm sm:col-span-2">
                            Título
                            <input
                                className="ui-field"
                                name="title"
                                required
                                maxLength={255}
                                defaultValue={document.title}
                            />
                        </label>
                        <label className="grid gap-1 text-sm">
                            Categoría
                            <Select name="category" defaultValue={document.category}>
                                {categories.map(([value, label]) => (
                                    <option key={value} value={value}>
                                        {label}
                                    </option>
                                ))}
                            </Select>
                        </label>
                        <label className="grid gap-1 text-sm">
                            Fecha del documento
                            <input
                                className="ui-field"
                                type="date"
                                name="document_date"
                                defaultValue={document.documentDate ?? ''}
                            />
                        </label>
                        <label className="grid gap-1 text-sm sm:col-span-2">
                            Descripción
                            <textarea
                                className="ui-field min-h-28"
                                name="description"
                                maxLength={12000}
                                defaultValue={document.description ?? ''}
                            />
                        </label>
                    </Card>
                ) : (
                    <>
                        <Card className="grid gap-4 p-5 sm:grid-cols-2">
                            <h2 className="text-lg font-semibold sm:col-span-2">Archivo y descripción</h2>
                            <label className="grid gap-1 text-sm sm:col-span-2">
                                Archivo
                                <input
                                    className="ui-field"
                                    type="file"
                                    name="file"
                                    required
                                    accept=".pdf,.jpg,.jpeg,.png,.webp,.docx,.xlsx"
                                />
                                <span className="text-xs text-muted">PDF, JPG, PNG, WebP, DOCX o XLSX sin macros.</span>
                            </label>
                            <label className="grid gap-1 text-sm sm:col-span-2">
                                Título
                                <input className="ui-field" name="title" required maxLength={255} />
                            </label>
                            <label className="grid gap-1 text-sm">
                                Categoría
                                <Select name="category" defaultValue="other">
                                    {categories.map(([value, label]) => (
                                        <option key={value} value={value}>
                                            {label}
                                        </option>
                                    ))}
                                </Select>
                            </label>
                            <label className="grid gap-1 text-sm">
                                Fecha del documento
                                <input className="ui-field" type="date" name="document_date" />
                            </label>
                            <label className="grid gap-1 text-sm sm:col-span-2">
                                Descripción
                                <textarea className="ui-field min-h-28" name="description" maxLength={12000} />
                            </label>
                        </Card>
                        <Card className="grid gap-4 p-5 sm:grid-cols-2">
                            <h2 className="text-lg font-semibold sm:col-span-2">Asociación (opcional)</h2>
                            <label className="grid gap-1 text-sm">
                                Comunidad
                                <Select name="community_id" defaultValue={selected?.communityId ?? ''}>
                                    <option value="">Documento general</option>
                                    {communities.map((community) => (
                                        <option key={community.id} value={community.id}>
                                            {community.name}
                                        </option>
                                    ))}
                                </Select>
                            </label>
                            <label className="grid gap-1 text-sm">
                                Inmueble
                                <Select name="property_id" defaultValue={selected?.propertyId ?? ''}>
                                    <option value="">Sin inmueble</option>
                                    {properties.map((property) => (
                                        <option key={property.id} value={property.id}>
                                            {property.reference}
                                        </option>
                                    ))}
                                </Select>
                            </label>
                            <label className="grid gap-1 text-sm">
                                Incidencia
                                <Select name="incident_id" defaultValue={selected?.incidentId ?? ''}>
                                    <option value="">Sin incidencia</option>
                                    {incidents.map((incident) => (
                                        <option key={incident.id} value={incident.id}>
                                            {incident.reference} · {incident.title}
                                        </option>
                                    ))}
                                </Select>
                            </label>
                            <label className="grid gap-1 text-sm">
                                Propietario (solo owner/admin)
                                <Select name="owner_id" defaultValue={selected?.ownerId ?? ''}>
                                    <option value="">Sin propietario</option>
                                    {owners.map((owner) => (
                                        <option key={owner.id} value={owner.id}>
                                            {owner.name}
                                        </option>
                                    ))}
                                </Select>
                            </label>
                        </Card>
                    </>
                )}
                <div className="flex flex-wrap gap-3">
                    <button className="ui-button ui-button-primary">
                        {editing ? 'Guardar cambios' : 'Subir documento'}
                    </button>
                    <Link
                        className="ui-button ui-button-outline"
                        href={editing ? `/documents/${document.id}` : '/documents'}
                    >
                        Cancelar
                    </Link>
                </div>
            </Form>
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
