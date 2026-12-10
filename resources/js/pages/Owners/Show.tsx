import { Form, Link } from '@inertiajs/react';
import { Card, PageHeader } from '../../components/ui/primitives';
import type { Owner } from './types';
export default function Show({ owner }: { owner: Owner }) {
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
                    <Link className="ui-button ui-button-primary" href={`/owners/${owner.id}/edit`}>
                        Editar
                    </Link>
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
            <Card className="mt-5 p-5">
                <h2 className="mb-3 font-semibold">Estado</h2>
                <Form method="patch" action={`/owners/${owner.id}/status`} className="flex flex-wrap gap-3">
                    <select className="rounded border p-2" name="status" defaultValue={owner.status}>
                        <option value="active">Activo</option>
                        <option value="inactive">Inactivo</option>
                        <option value="archived">Archivado</option>
                    </select>
                    <button className="ui-button ui-button-outline">Guardar estado</button>
                </Form>
            </Card>
        </>
    );
}
