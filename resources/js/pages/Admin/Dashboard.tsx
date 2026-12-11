import { IconBuilding, IconMail, IconShieldCheck, IconUsers } from '@tabler/icons-react';
import { useMemo } from 'react';
import { ChartCard, DistributionChart, TrendChart, count, useChartTheme } from '../../components/dashboard/charts';
import { ActivityFeed, MetricStrip, PanelLink } from '../../components/dashboard/panels';

type Totals = {
    organizationsTotal: number;
    organizationsActive: number;
    organizationsInactive: number;
    usersTotal: number;
    usersActive: number;
    usersInactive: number;
    superadmins: number;
    activeSuperadmins: number;
    invitationsPending: number;
    invitationsAccepted: number;
    invitationsCancelled: number;
    invitationsExpired: number;
};
type Props = {
    totals: Totals;
    registrations: { date: string; users: number; organizations: number }[];
    activity: { id: string; title: string; kind: string; at: string; href: string }[];
};

const labels: Record<string, string> = {
    organization_created: 'Organización creada',
    user_created: 'Cuenta creada',
    invitation_accepted: 'Invitación aceptada',
};

export default function AdminDashboard({ totals, registrations, activity }: Props) {
    const theme = useChartTheme();
    const dates = useMemo(() => registrations.map(({ date }) => date), [registrations]);
    const series = useMemo(
        () =>
            [
                {
                    name: 'Organizaciones',
                    color: 'primary',
                    values: registrations.map(({ organizations }) => organizations),
                },
                { name: 'Usuarios', color: 'info', values: registrations.map(({ users }) => users) },
            ] as const,
        [registrations],
    );

    return (
        <div className="grid gap-4 sm:gap-5">
            <header>
                <h1 className="text-[1.7rem] leading-tight font-semibold tracking-tight sm:text-[2rem]">
                    Administración global
                </h1>
                <p className="mt-1 text-sm text-muted">Organizaciones, cuentas e invitaciones de la plataforma</p>
            </header>
            <MetricStrip
                metrics={[
                    {
                        label: 'Organizaciones',
                        value: totals.organizationsTotal,
                        context: `${count(totals.organizationsActive)} activas · ${count(totals.organizationsInactive)} inactivas`,
                        href: '/admin/organizations',
                        icon: IconBuilding,
                    },
                    {
                        label: 'Usuarios',
                        value: totals.usersTotal,
                        context: `${count(totals.usersActive)} activos · ${count(totals.usersInactive)} inactivos`,
                        href: '/admin/users',
                        icon: IconUsers,
                    },
                    {
                        label: 'Invitaciones pendientes',
                        value: totals.invitationsPending,
                        context: `${count(totals.invitationsAccepted)} aceptadas`,
                        href: '/admin/invitations',
                        icon: IconMail,
                        accent: true,
                    },
                    {
                        label: 'Superadministradores',
                        value: totals.superadmins,
                        context: `${count(totals.activeSuperadmins)} activos`,
                        href: '/admin/users',
                        icon: IconShieldCheck,
                    },
                ]}
            />
            <div className="grid min-w-0 gap-4 lg:grid-cols-[minmax(0,1.8fr)_minmax(0,1fr)] sm:gap-5">
                <div className="grid min-w-0 content-start gap-4 sm:gap-5">
                    <ChartCard title="Altas en FincaFlow" description="Evolución mensual de los últimos 12 meses">
                        <TrendChart
                            dates={dates}
                            series={series}
                            theme={theme}
                            monthly
                            empty="No se han registrado altas en los últimos 12 meses."
                        />
                    </ChartCard>
                    <div className="grid min-w-0 gap-4 md:grid-cols-2 sm:gap-5">
                        <ChartCard
                            title="Estado de las organizaciones"
                            link={<PanelLink href="/admin/organizations">Gestionar</PanelLink>}
                        >
                            <DistributionChart
                                theme={theme}
                                entries={[
                                    { label: 'Activas', color: 'primary', value: totals.organizationsActive },
                                    { label: 'Inactivas', color: 'muted', value: totals.organizationsInactive },
                                ]}
                            />
                        </ChartCard>
                        <ChartCard
                            title="Estado de las cuentas"
                            link={<PanelLink href="/admin/users">Gestionar</PanelLink>}
                        >
                            <DistributionChart
                                theme={theme}
                                entries={[
                                    { label: 'Activas', color: 'info', value: totals.usersActive },
                                    { label: 'Inactivas', color: 'muted', value: totals.usersInactive },
                                ]}
                            />
                        </ChartCard>
                    </div>
                </div>
                <aside className="grid min-w-0 content-start gap-4 sm:gap-5">
                    <ChartCard
                        title="Invitaciones globales"
                        link={<PanelLink href="/admin/invitations">Ver invitaciones</PanelLink>}
                    >
                        <DistributionChart
                            theme={theme}
                            type="bar"
                            entries={[
                                { label: 'Pendientes', color: 'warning', value: totals.invitationsPending },
                                { label: 'Aceptadas', color: 'primary', value: totals.invitationsAccepted },
                                { label: 'Canceladas', color: 'muted', value: totals.invitationsCancelled },
                                { label: 'Caducadas', color: 'danger', value: totals.invitationsExpired },
                            ]}
                            empty="Todavía no hay invitaciones globales."
                        />
                    </ChartCard>
                    <ActivityFeed
                        items={activity.map((item) => ({ ...item, label: labels[item.kind] ?? 'Actualización' }))}
                    />
                </aside>
            </div>
        </div>
    );
}
