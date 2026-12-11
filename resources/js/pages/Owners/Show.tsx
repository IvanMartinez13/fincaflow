import { Form, Link } from '@inertiajs/react';
import { Card, PageHeader } from '../../components/ui/primitives';
import type { Owner } from './types';
import { RelatedList, type RelatedDocument } from '../Documents/RelatedList';
export default function Show({
    owner,
    ownerships,
    canManage,
    documents,
}: {
    owner: Owner;
    ownerships: {
        id: string;
        ownership_percentage: string;
        start_date: string;
        end_date: string | null;
        current: boolean;
        property: { id: string; name: string | null; reference: string; community: string | null };
    }[];
    canManage: boolean;
    documents: RelatedDocument[];
}) {
    const type = owner.owner_type === 'company' ? 'Persona jurídica' : 'Persona física';
    const state = { active: 'Activo', inactive: 'Inactivo', archived: 'Archivado' }[owner.status];
    return (
        <>
            <PageHeader
                title={
                    owner.owner_type === 'company'
                        ? (owner.company_name ?? 'Propietario')
                        : `${owner.first_name ?? ''} ${owner.last_name ?? ''}`
                }
                description={type}
                actions={
                    canManage && (
                        <Link className="ui-button ui-button-primary" href={`/owners/${owner.id}/edit`}>
                            Editar
                        </Link>
                    )
                }
            />
            <Card className="p-5">
                <dl className="grid gap-4 sm:grid-cols-2">
                    {Object.entries({
                        Tipo: type,
                        Estado: state,
                        'Identificación fiscal': owner.tax_id,
                        Correo: owner.email,
                        Teléfono: owner.phone,
                        Dirección: owner.address,
                        'Código postal': owner.postal_code,
                        Municipio: owner.city,
                        Provincia: owner.province,
                        País: owner.country,
                        'Idioma preferido': owner.preferred_language,
                        Observaciones: owner.notes,
                    }).map(([label, value]) => (
                        <div key={label}>
                            <dt className="text-sm text-muted">{label}</dt>
                            <dd>{value || '—'}</dd>
                        </div>
                    ))}
                </dl>
            </Card>
            <Card className="mt-5 overflow-hidden">
                <div className="p-5">
                    <h2 className="text-lg font-semibold">Inmuebles vinculados</h2>
                </div>
                {ownerships.length ? (
                    ownerships.map((row) => (
                        <div
                            className="flex flex-wrap items-center justify-between gap-3 border-t border-line px-5 py-3"
                            key={row.id}
                        >
                            <div>
                                <Link className="text-link" href={`/properties/${row.property.id}`}>
                                    {row.property.name || row.property.reference} · {row.property.reference}
                                </Link>
                                <p className="text-sm text-muted">
                                    {row.property.community || 'Comunidad'} · {row.current ? 'Vigente' : 'Histórica'} ·{' '}
                                    {row.start_date} – {row.end_date || 'Sin fecha de fin'}
                                </p>
                            </div>
                            <span className="font-medium">{row.ownership_percentage} %</span>
                        </div>
                    ))
                ) : (
                    <p className="px-5 pb-5 text-sm text-muted">
                        No hay inmuebles relacionados en las comunidades a las que tienes acceso.
                    </p>
                )}
            </Card>
            {canManage && (
                <Card className="mt-5 p-5">
                    <h2 className="mb-3 font-semibold">Estado del propietario</h2>
                    <Form method="patch" action={`/owners/${owner.id}/status`} className="flex flex-wrap gap-3">
                        <select className="rounded border p-2" name="status" defaultValue={owner.status}>
                            <option value="active">Activo</option>
                            <option value="inactive">Inactivo</option>
                            <option value="archived">Archivado</option>
                        </select>
                        <button className="ui-button ui-button-outline">Guardar estado</button>
                    </Form>
                </Card>
            )}
            <RelatedList
                documents={documents}
                createHref={`/documents/create?owner_id=${owner.id}`}
                canUpload={canManage}
            />
        </>
    );
}
