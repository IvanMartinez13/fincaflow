import { Form, Link } from '@inertiajs/react';
import { Card, PageHeader } from '../../components/ui/primitives';

type DocumentInfo = {
    id: string;
    title: string;
    description?: string | null;
    categoryLabel: string;
    filename: string;
    mimeType: string;
    sizeBytes: number;
    documentDate?: string | null;
    status: 'active' | 'archived';
    statusLabel: string;
    previewable: boolean;
    communityId?: string | null;
    communityName?: string | null;
    propertyReference?: string | null;
    incidentReference?: string | null;
    ownerName?: string | null;
    uploader: string;
};

export default function Show({ document, canManage }: { document: DocumentInfo; canManage: boolean }) {
    const size =
        document.sizeBytes < 1024 * 1024
            ? `${Math.max(1, Math.round(document.sizeBytes / 1024))} KB`
            : `${(document.sizeBytes / 1024 / 1024).toFixed(1)} MB`;
    return (
        <>
            <PageHeader
                title={document.title}
                description={document.filename}
                actions={
                    <div className="flex flex-wrap gap-2">
                        <a className="ui-button ui-button-primary" href={`/documents/${document.id}/download`}>
                            Descargar
                        </a>
                        {canManage && (
                            <Link className="ui-button ui-button-outline" href={`/documents/${document.id}/edit`}>
                                Editar
                            </Link>
                        )}
                        {canManage && (
                            <Form
                                method="patch"
                                action={`/documents/${document.id}/${document.status === 'active' ? 'archive' : 'restore'}`}
                            >
                                <button className="ui-button ui-button-outline">
                                    {document.status === 'active' ? 'Archivar' : 'Restaurar'}
                                </button>
                            </Form>
                        )}
                    </div>
                }
            />
            <Card className="grid gap-4 p-5 sm:grid-cols-2">
                {[
                    ['Categoría', document.categoryLabel],
                    ['Estado', document.statusLabel],
                    ['Tamaño', size],
                    ['Fecha del documento', document.documentDate || '—'],
                    ['Subido por', document.uploader],
                    ['Comunidad', document.communityName || 'Documento general'],
                    ['Inmueble', document.propertyReference || '—'],
                    ['Incidencia', document.incidentReference || '—'],
                    ['Propietario', document.ownerName || '—'],
                ].map(([label, value]) => (
                    <div key={label}>
                        <dt className="text-sm text-muted">{label}</dt>
                        <dd>{value}</dd>
                    </div>
                ))}
                <div className="sm:col-span-2">
                    <dt className="text-sm text-muted">Descripción</dt>
                    <dd className="whitespace-pre-wrap">{document.description || '—'}</dd>
                </div>
            </Card>
            {document.previewable && (
                <section className="mt-5">
                    <h2 className="mb-3 text-lg font-semibold">Vista previa</h2>
                    {document.mimeType.startsWith('image/') ? (
                        <Card className="grid place-items-center overflow-hidden p-2">
                            <img
                                className="max-h-[75vh] max-w-full object-contain"
                                src={`/documents/${document.id}/preview`}
                                alt={document.title}
                            />
                        </Card>
                    ) : (
                        <Card className="overflow-hidden">
                            <iframe
                                title={`Vista previa de ${document.title}`}
                                src={`/documents/${document.id}/preview`}
                                className="h-[70vh] min-h-96 w-full"
                            />
                        </Card>
                    )}
                </section>
            )}
        </>
    );
}
