import { Link } from '@inertiajs/react';
import { IconFile } from '@tabler/icons-react';
import { Badge, Card } from '../../components/ui/primitives';

export type RelatedDocument = {
    id: string;
    title: string;
    categoryLabel: string;
    filename: string;
    statusLabel: string;
};

export function RelatedList({
    documents,
    createHref,
    canUpload,
}: {
    documents: RelatedDocument[];
    createHref: string;
    canUpload: boolean;
}) {
    return (
        <Card id="documentos" className="mt-5 scroll-mt-24 overflow-hidden">
            <div className="flex flex-wrap items-center justify-between gap-3 p-5">
                <div>
                    <h2 className="text-lg font-semibold">Documentos</h2>
                </div>
                {canUpload && (
                    <Link className="ui-button ui-button-primary" href={createHref}>
                        Subir documento
                    </Link>
                )}
            </div>
            {documents.length ? (
                <div className="divide-y divide-line">
                    {documents.map((document) => (
                        <Link
                            key={document.id}
                            href={`/documents/${document.id}`}
                            className="flex flex-wrap items-center justify-between gap-3 px-5 py-3 hover:bg-canvas"
                        >
                            <span className="flex min-w-0 items-center gap-3">
                                <IconFile aria-hidden className="size-5 shrink-0 text-secondary" />
                                <span className="min-w-0">
                                    <strong className="block font-semibold wrap-anywhere">{document.title}</strong>
                                    <span className="text-sm wrap-anywhere text-muted">{document.filename}</span>
                                </span>
                            </span>
                            <Badge>
                                {document.categoryLabel} · {document.statusLabel}
                            </Badge>
                        </Link>
                    ))}
                </div>
            ) : (
                <p className="px-5 pb-5 text-sm text-muted">Todavía no hay documentos vinculados.</p>
            )}
        </Card>
    );
}
