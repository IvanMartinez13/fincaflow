import { Link } from '@inertiajs/react';
import { IconArrowUpRight, IconBuilding, IconMail, IconShieldCheck, IconUsers } from '@tabler/icons-react';
import { Card, PageHeader } from '../../components/ui/primitives';

interface Props {
    organizations: number;
    users: number;
    superadmins: number;
    invitations: number;
}

export default function AdminDashboard({ organizations, users, superadmins, invitations }: Props) {
    const metrics = [
        {
            label: 'Organizaciones activas',
            value: organizations,
            href: '/admin/organizations?status=active',
            icon: IconBuilding,
        },
        { label: 'Usuarios activos', value: users, href: '/admin/users?active=true', icon: IconUsers },
        {
            label: 'Superadministradores activos',
            value: superadmins,
            href: '/admin/users?active=true',
            icon: IconShieldCheck,
        },
        { label: 'Invitaciones globales pendientes', value: invitations, href: '/admin/invitations', icon: IconMail },
    ];
    return (
        <>
            <PageHeader
                title="Administración global"
                description="Gestiona las cuentas y organizaciones de FincaFlow."
            />
            <div className="grid gap-4 sm:grid-cols-2 2xl:grid-cols-4">
                {metrics.map(({ label, value, href, icon: Icon }) => (
                    <Card key={label}>
                        <Link href={href} className="block rounded-xl p-5 hover:bg-canvas">
                            <div className="mb-4 flex items-center justify-between">
                                <Icon className="size-5 text-secondary" aria-hidden />
                                <IconArrowUpRight className="size-4 text-muted" aria-hidden />
                            </div>
                            <p className="text-sm text-muted">{label}</p>
                            <p className="mt-1 text-3xl font-semibold tabular-nums">{value.toLocaleString('es-ES')}</p>
                        </Link>
                    </Card>
                ))}
            </div>
        </>
    );
}
