import { Form, Link } from '@inertiajs/react';
import { Card, PageHeader } from '../../components/ui/primitives';
import type { Property } from './types';
export default function Show({
    property,
    canManage,
    canEdit,
}: {
    property: Property;
    canManage: boolean;
    canEdit: boolean;
}) {
    const typeLabels: Record<string, string> = {
        residential: 'Residencial',
        commercial: 'Comercial',
        garage: 'Garaje',
        storage: 'Trastero',
        office: 'Oficina',
        other: 'Otro',
    };
    const statusLabels: Record<string, string> = { active: 'Activo', inactive: 'Inactivo', archived: 'Archivado' };
    return (
        <>
            <PageHeader
                title={property.name || property.reference}
                description={property.reference}
                actions={
                    canEdit && (
                        <Link className="ui-button ui-button-primary" href={`/properties/${property.id}/edit`}>
                            Editar
                        </Link>
                    )
                }
            />
            <Card className="p-5">
                <dl className="grid gap-4 sm:grid-cols-2">
                    {Object.entries({
                        Comunidad: property.community?.name,
                        Tipo: typeLabels[property.property_type] ?? property.property_type,
                        Estado: statusLabels[property.status] ?? property.status,
                        Bloque: property.block,
                        Escalera: property.staircase,
                        Planta: property.floor,
                        Puerta: property.door,
                        'Referencia catastral': property.cadastral_reference,
                        'Superficie construida': property.built_area,
                        'Superficie útil': property.usable_area,
                        'Coeficiente (%)': property.participation_coefficient,
                        Observaciones: property.notes,
                    }).map(([k, v]) => (
                        <div key={k}>
                            <dt className="text-sm text-muted">{k}</dt>
                            <dd>{v || '—'}</dd>
                        </div>
                    ))}
                </dl>
            </Card>
            {canManage && (
                <Card className="mt-5 p-5">
                    <h2 className="mb-3 font-semibold">Estado</h2>
                    <Form method="patch" action={`/properties/${property.id}/status`} className="flex gap-3">
                        <select className="rounded border p-2" name="status" defaultValue={property.status}>
                            <option value="active">Activo</option>
                            <option value="inactive">Inactivo</option>
                            <option value="archived">Archivado</option>
                        </select>
                        <button className="ui-button ui-button-outline">Guardar estado</button>
                    </Form>
                </Card>
            )}
        </>
    );
}
