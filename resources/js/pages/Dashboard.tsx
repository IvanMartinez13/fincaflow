import { Link, router } from '@inertiajs/react';
import {
    IconAlertCircle,
    IconArrowRight,
    IconBuildingCommunity,
    IconCalendarTime,
    IconClipboardList,
    IconDoor,
    IconFileUpload,
    IconFiles,
    IconFlame,
    IconPlus,
    IconTool,
    IconUserCheck,
    IconUserOff,
    IconUsers,
} from '@tabler/icons-react';
import { useMemo, useState } from 'react';
import {
    ChartCard,
    DistributionChart,
    Sparkline,
    TrendChart,
    count,
    useChartTheme,
} from '../components/dashboard/charts';
import { ActivityFeed, MetricStrip, PanelLink } from '../components/dashboard/panels';
import { DropdownMenu, MenuItem } from '../components/ui/overlays';
import { Button, Card, EmptyState, Field, Select } from '../components/ui/primitives';

type Period = '7' | '30' | '90' | 'year';
type Filters = { period: Period; communityId: string | null };
type Community = { id: string; name: string };
type Attention = {
    urgent: number;
    overdue: number;
    unassigned: number;
    mine: number;
    incompleteOwnership: number;
    latestIncident: string | null;
};
type Overview = {
    activeCommunities: number;
    propertyCount: number;
    ownerCount: number;
    documentCount: number;
    incidentCount: number;
    openIncidents: number;
    statuses: Record<string, number>;
    priorities: Record<string, number>;
    propertyTypes: Record<string, number>;
    documentCategories: Record<string, number>;
    period: { reported: number; resolved: number; previousReported: number; previousResolved: number };
    evolution: { date: string; reported: number; resolved: number }[];
    attention: Attention;
    communityAttention: { id: string; name: string; open: number; overdue: number; urgent: number }[];
    activity: {
        id: string;
        kind: string;
        resourceId: string;
        title: string;
        detail: string | null;
        actor: string | null;
        community: string | null;
        at: string;
    }[];
};
type QuickActions = {
    community: boolean;
    property: boolean;
    owner: boolean;
    incident: boolean;
    generalDocument: boolean;
    communityDocument: boolean;
    incidentDocument: boolean;
};
type Props = {
    organization: { name: string; slug: string; role: string; canViewMembers: boolean } | null;
    filters: Filters;
    communities: Community[];
    actions: QuickActions;
    overview: Overview;
};

const periods: Record<Period, string> = {
    '7': 'Últimos 7 días',
    '30': 'Últimos 30 días',
    '90': 'Últimos 90 días',
    year: 'Año actual',
};
const statusLabels = [
    ['open', 'Abiertas', 'info'],
    ['in_progress', 'En curso', 'primary'],
    ['pending', 'Pendientes', 'warning'],
    ['resolved', 'Resueltas', 'success'],
    ['closed', 'Cerradas', 'muted'],
] as const;
const priorities = [
    ['urgent', 'Urgente', 'danger'],
    ['high', 'Alta', 'warning'],
    ['medium', 'Media', 'info'],
    ['low', 'Baja', 'muted'],
] as const;
const propertyTypes = [
    ['residential', 'Viviendas', 'primary'],
    ['commercial', 'Locales comerciales', 'info'],
    ['garage', 'Garajes', 'sidebar'],
    ['storage', 'Trasteros', 'success'],
    ['office', 'Oficinas', 'warning'],
    ['other', 'Otros', 'muted'],
] as const;
const documentCategories = [
    ['minutes', 'Actas'],
    ['contract', 'Contratos'],
    ['invoice', 'Facturas'],
    ['quotation', 'Presupuestos'],
    ['insurance', 'Seguros'],
    ['certificate', 'Certificados'],
    ['maintenance', 'Mantenimiento'],
    ['photograph', 'Fotografías'],
    ['other', 'Otros'],
] as const;
const activityLabels: Record<string, string> = {
    incident_created: 'Incidencia registrada',
    incident_status_changed: 'Cambio de estado',
    incident_priority_changed: 'Cambio de prioridad',
    incident_assignment_changed: 'Cambio de responsable',
    incident_comment: 'Comentario',
    document_added: 'Documento incorporado',
    ownership_added: 'Titularidad registrada',
    ownership_ended: 'Fin de vigencia',
};

function withCommunity(path: string, communityId: string | null) {
    return communityId
        ? path + (path.includes('?') ? '&' : '?') + 'community_id=' + encodeURIComponent(communityId)
        : path;
}

export default function Dashboard({ organization, filters, communities, actions, overview }: Props) {
    const theme = useChartTheme();
    const [loading, setLoading] = useState(false);
    const dates = useMemo(() => overview.evolution.map(({ date }) => date), [overview.evolution]);
    const series = useMemo(
        () =>
            [
                { name: 'Registradas', color: 'info', values: overview.evolution.map(({ reported }) => reported) },
                { name: 'Resueltas', color: 'primary', values: overview.evolution.map(({ resolved }) => resolved) },
            ] as const,
        [overview.evolution],
    );
    const distributions = useMemo(
        () => ({
            states: statusLabels.map(([key, label, color]) => ({ label, color, value: overview.statuses[key] ?? 0 })),
            priority: priorities.map(([key, label, color]) => ({ label, color, value: overview.priorities[key] ?? 0 })),
            properties: propertyTypes.map(([key, label, color]) => ({
                label,
                color,
                value: overview.propertyTypes[key] ?? 0,
            })),
            documents: documentCategories.map(([key, label]) => ({
                label,
                color: 'primary' as const,
                value: overview.documentCategories[key] ?? 0,
            })),
        }),
        [overview.statuses, overview.priorities, overview.propertyTypes, overview.documentCategories],
    );

    if (!organization)
        return (
            <>
                <h1 className="mb-5 text-3xl font-semibold tracking-tight">Panel principal</h1>
                <EmptyState
                    icon={<IconBuildingCommunity aria-hidden className="size-6" />}
                    title="Aún no tienes organizaciones"
                    description="Contacta con la persona que administra tu cuenta para solicitar acceso a una gestoría."
                    action={
                        <Link href="/organizations" className="ui-button ui-button-outline">
                            Ver organizaciones
                        </Link>
                    }
                />
            </>
        );

    const href = (path: string) => withCommunity(path, filters.communityId);
    const selectedCommunity = communities.find(({ id }) => id === filters.communityId);
    const ownerScope = selectedCommunity || !actions.owner;
    const pending = 'follow_up=open';
    const { attention, period } = overview;
    const alerts = [
        {
            label: 'Urgentes sin resolver',
            value: attention.urgent,
            icon: IconFlame,
            color: 'text-danger-ink',
            url: href('/incidents?' + pending + '&priority=urgent'),
        },
        {
            label: 'Fuera de plazo',
            value: attention.overdue,
            icon: IconCalendarTime,
            color: 'text-warning-ink',
            url: href('/incidents?follow_up=overdue&sort=due_date'),
        },
        {
            label: 'Sin responsable',
            value: attention.unassigned,
            icon: IconUserOff,
            color: 'text-muted',
            url: href('/incidents?follow_up=unassigned'),
        },
        {
            label: 'Asignadas a mí',
            value: attention.mine,
            icon: IconUserCheck,
            color: 'text-secondary',
            url: href('/incidents?follow_up=mine'),
        },
        {
            label: 'Titularidad incompleta',
            value: attention.incompleteOwnership,
            icon: IconClipboardList,
            color: 'text-muted',
            url: href('/properties?ownership=incomplete'),
        },
    ];

    function updateFilters(event: React.FormEvent<HTMLFormElement>) {
        event.preventDefault();
        const form = new FormData(event.currentTarget);
        const communityId = form.get('community_id');
        const selectedPeriod = form.get('period');
        if (typeof selectedPeriod !== 'string') return;
        router.get(
            '/dashboard',
            {
                period: selectedPeriod,
                ...(typeof communityId === 'string' && communityId && { community_id: communityId }),
            },
            {
                only: ['filters', 'overview'],
                preserveScroll: true,
                preserveState: true,
                onStart: () => setLoading(true),
                onFinish: () => setLoading(false),
            },
        );
    }

    return (
        <div className="grid gap-4 sm:gap-5">
            <header className="flex flex-wrap items-center justify-between gap-3">
                <div className="min-w-0">
                    <h1 className="text-[1.7rem] leading-tight font-semibold tracking-tight sm:text-[2rem]">
                        Panel principal
                    </h1>
                    <p className="mt-1 text-sm wrap-anywhere text-muted">{organization.name}</p>
                </div>
                <QuickMenu
                    actions={actions}
                    communityId={filters.communityId}
                    communities={communities}
                    latestIncident={attention.latestIncident}
                />
            </header>

            <Card className="px-3 py-3 sm:px-4">
                <form
                    key={filters.period + ':' + filters.communityId}
                    action="/dashboard"
                    method="get"
                    onSubmit={updateFilters}
                    className="grid grid-cols-2 items-end gap-2 sm:flex sm:flex-wrap sm:gap-3"
                >
                    <div className="sm:min-w-40">
                        <Field id="dashboard-period" label="Periodo">
                            <Select id="dashboard-period" name="period" defaultValue={filters.period}>
                                {Object.entries(periods).map(([key, label]) => (
                                    <option value={key} key={key}>
                                        {label}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                    </div>
                    <div className="min-w-0 sm:max-w-80 sm:min-w-48">
                        <Field id="dashboard-community" label="Comunidad">
                            <Select
                                id="dashboard-community"
                                name="community_id"
                                defaultValue={filters.communityId ?? ''}
                            >
                                <option value="">Todas las accesibles</option>
                                {communities.map(({ id, name }) => (
                                    <option value={id} key={id}>
                                        {name}
                                    </option>
                                ))}
                            </Select>
                        </Field>
                    </div>
                    <div className="col-span-2 flex items-center gap-2">
                        <Button type="submit" variant="outline" busy={loading}>
                            {loading ? 'Actualizando…' : 'Aplicar filtros'}
                        </Button>
                        {(filters.communityId || filters.period !== '30') && (
                            <Link className="ui-button text-muted hover:bg-canvas" href="/dashboard">
                                Restablecer
                            </Link>
                        )}
                    </div>
                    <span role="status" className="sr-only">
                        {loading ? 'Actualizando el panel' : ''}
                    </span>
                </form>
            </Card>

            <div className="grid gap-4 sm:gap-5" aria-busy={loading}>
                <MetricStrip
                    metrics={[
                        {
                            label: 'Comunidades activas',
                            value: overview.activeCommunities,
                            context: 'En gestión',
                            href: filters.communityId
                                ? '/communities/' + filters.communityId
                                : '/communities?status=active',
                            icon: IconBuildingCommunity,
                        },
                        {
                            label: 'Inmuebles',
                            value: overview.propertyCount,
                            context: 'Inventario actual',
                            href: href('/properties'),
                            icon: IconDoor,
                        },
                        {
                            label: 'Propietarios',
                            value: overview.ownerCount,
                            context: ownerScope ? 'Vinculados al ámbito' : 'En la organización',
                            href: filters.communityId
                                ? '/communities/' + filters.communityId + '#propietarios'
                                : '/owners',
                            icon: IconUsers,
                        },
                        {
                            label: 'Incidencias abiertas',
                            value: overview.openIncidents,
                            context: 'Sin resolver a día de hoy',
                            href: href('/incidents?' + pending),
                            icon: IconTool,
                            accent: true,
                        },
                        {
                            label: 'Documentos',
                            value: overview.documentCount,
                            context: 'Archivos registrados',
                            href: href('/documents'),
                            icon: IconFiles,
                        },
                    ]}
                />

                <div className="grid min-w-0 gap-4 lg:grid-cols-[minmax(0,1.8fr)_minmax(0,1fr)] sm:gap-5">
                    <div className="contents lg:col-start-2 lg:row-start-1 lg:grid lg:min-w-0 lg:content-start lg:gap-5">
                        <Card className="min-w-0 overflow-hidden">
                            <div className="flex items-center gap-2 px-4 py-4 sm:px-5">
                                <IconAlertCircle aria-hidden className="size-5 shrink-0 text-warning-ink" />
                                <div>
                                    <h2 className="font-semibold tracking-tight">Requieren atención</h2>
                                    <p className="mt-0.5 text-xs text-muted">Pendientes a día de hoy</p>
                                </div>
                            </div>
                            <ul className="divide-y divide-line border-t border-line">
                                {alerts.map(({ label, value, icon: Symbol, color, url }) => (
                                    <li key={label}>
                                        <Link
                                            href={url}
                                            className="group flex min-h-11 items-center gap-2.5 px-4 py-2 text-sm outline-offset-[-3px] hover:bg-primary-soft/50 sm:px-5"
                                        >
                                            <Symbol aria-hidden className={'size-4 shrink-0 ' + color} />
                                            <span className="flex-1">{label}</span>
                                            <strong
                                                className={
                                                    'font-semibold tabular-nums ' + (value ? color : 'text-muted')
                                                }
                                            >
                                                {count(value)}
                                            </strong>
                                            <IconArrowRight
                                                aria-hidden
                                                className="size-3.5 shrink-0 text-muted group-hover:text-secondary"
                                            />
                                        </Link>
                                    </li>
                                ))}
                            </ul>
                        </Card>

                        <aside className="grid min-w-0 content-start gap-4 sm:gap-5">
                            {!selectedCommunity && (
                                <Card className="min-w-0 overflow-hidden">
                                    <div className="flex flex-wrap items-center justify-between gap-2 px-4 py-4 sm:px-5">
                                        <h2 className="font-semibold tracking-tight">Comunidades con avisos</h2>
                                        <PanelLink href="/communities">Ver todas</PanelLink>
                                    </div>
                                    {overview.communityAttention.length ? (
                                        <ul className="divide-y divide-line border-t border-line">
                                            {overview.communityAttention.map(({ id, name, open, urgent, overdue }) => (
                                                <li key={id}>
                                                    <Link
                                                        href={'/communities/' + id + '#incidencias'}
                                                        className="block px-4 py-3 outline-offset-[-3px] hover:bg-primary-soft/45 sm:px-5"
                                                    >
                                                        <p className="text-sm font-semibold wrap-anywhere">{name}</p>
                                                        <p className="mt-1 flex flex-wrap gap-x-3 gap-y-1 text-xs text-muted">
                                                            <span>{count(open)} sin resolver</span>
                                                            {urgent > 0 && (
                                                                <span className="text-danger-ink">
                                                                    {count(urgent)} urgentes
                                                                </span>
                                                            )}
                                                            {overdue > 0 && (
                                                                <span className="text-warning-ink">
                                                                    {count(overdue)} fuera de plazo
                                                                </span>
                                                            )}
                                                        </p>
                                                    </Link>
                                                </li>
                                            ))}
                                        </ul>
                                    ) : (
                                        <p className="px-5 pb-4 text-sm text-muted">
                                            No hay incidencias urgentes ni fuera de plazo.
                                        </p>
                                    )}
                                </Card>
                            )}
                            <ActivityFeed
                                description={periods[filters.period]}
                                items={overview.activity.map((item) => ({
                                    ...item,
                                    label: activityLabels[item.kind] ?? 'Actualización',
                                    dateOnly: item.kind === 'ownership_ended',
                                    href: item.kind.startsWith('incident_')
                                        ? '/incidents/' + item.resourceId
                                        : item.kind === 'document_added'
                                          ? '/documents/' + item.resourceId
                                          : '/properties/' + item.resourceId + '#propietarios',
                                    context: [item.actor, item.community].filter(Boolean).join(' · '),
                                }))}
                            />
                            {organization.canViewMembers && (
                                <Card className="px-4 py-2 sm:px-5">
                                    <PanelLink
                                        href={'/organizations/' + encodeURIComponent(organization.slug) + '/members'}
                                    >
                                        Ver miembros de la gestoría
                                    </PanelLink>
                                </Card>
                            )}
                        </aside>
                    </div>

                    <div className="contents lg:col-start-1 lg:row-start-1 lg:grid lg:min-w-0 lg:content-start lg:gap-5">
                        <ChartCard
                            title="Evolución de incidencias"
                            description={periods[filters.period]}
                            link={<PanelLink href={href('/incidents')}>Ver incidencias</PanelLink>}
                        >
                            <div className="mx-4 mt-4 grid grid-cols-2 gap-px overflow-hidden rounded-lg border border-line bg-line sm:mx-5">
                                {[
                                    {
                                        label: 'Registradas',
                                        value: period.reported,
                                        previous: period.previousReported,
                                        trend: series[0],
                                    },
                                    {
                                        label: 'Resueltas',
                                        value: period.resolved,
                                        previous: period.previousResolved,
                                        trend: series[1],
                                    },
                                ].map(({ label, value, previous, trend }) => (
                                    <div
                                        key={label}
                                        className="flex min-w-0 flex-wrap items-center justify-between gap-2 bg-canvas px-3 py-2 sm:px-4"
                                    >
                                        <div className="min-w-0">
                                            <p className="text-xs text-muted">{label}</p>
                                            <p className="my-0.5 text-xl font-semibold tabular-nums">{count(value)}</p>
                                            <p className="text-xs text-muted">Periodo previo: {count(previous)}</p>
                                        </div>
                                        <div className="hidden xl:block">
                                            <Sparkline values={trend.values} color={trend.color} theme={theme} />
                                        </div>
                                    </div>
                                ))}
                            </div>
                            <TrendChart
                                dates={dates}
                                series={series}
                                theme={theme}
                                monthly={filters.period === 'year'}
                                empty="Sin registros ni resoluciones en el periodo."
                            />
                        </ChartCard>

                        <div className="grid min-w-0 content-start gap-4 sm:gap-5 md:grid-cols-2">
                            <ChartCard
                                title="Incidencias por estado"
                                description="Estado actual de todas las incidencias"
                            >
                                <DistributionChart theme={theme} entries={distributions.states} />
                            </ChartCard>
                            <ChartCard
                                title="Incidencias por prioridad"
                                description="Prioridad actual de todas las incidencias"
                            >
                                <DistributionChart theme={theme} entries={distributions.priority} type="bar" />
                            </ChartCard>
                            <ChartCard title="Tipos de inmueble" description="Composición del inventario">
                                <DistributionChart theme={theme} entries={distributions.properties} />
                            </ChartCard>
                            <ChartCard title="Categorías documentales" description="Clasificación del archivo">
                                <DistributionChart theme={theme} entries={distributions.documents} type="bar" />
                            </ChartCard>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    );
}

function QuickMenu({
    actions,
    communityId,
    communities,
    latestIncident,
}: {
    actions: QuickActions;
    communityId: string | null;
    communities: Community[];
    latestIncident: string | null;
}) {
    const documentCommunity = communityId ?? (communities.length === 1 ? communities[0].id : null);
    const items = [
        actions.community && { label: 'Nueva comunidad', href: '/communities/create', icon: IconBuildingCommunity },
        actions.property && {
            label: 'Nuevo inmueble',
            href: withCommunity('/properties/create', communityId),
            icon: IconDoor,
        },
        actions.owner && { label: 'Nuevo propietario', href: '/owners/create', icon: IconUsers },
        actions.incident && {
            label: 'Nueva incidencia',
            href: withCommunity('/incidents/create', communityId),
            icon: IconTool,
        },
        actions.generalDocument && {
            label: 'Subir documento',
            href: withCommunity('/documents/create', communityId),
            icon: IconFileUpload,
        },
        actions.communityDocument &&
            documentCommunity && {
                label: 'Subir documento',
                href: withCommunity('/documents/create', documentCommunity),
                icon: IconFileUpload,
            },
        actions.incidentDocument &&
            latestIncident && {
                label: 'Adjuntar a la última incidencia',
                href: '/documents/create?incident_id=' + latestIncident,
                icon: IconFileUpload,
            },
    ].filter((item) => !!item);
    if (!items.length) return null;
    return (
        <div className="flex flex-wrap gap-2">
            {actions.communityDocument && !documentCommunity && (
                <DropdownMenu
                    trigger={
                        <Button variant="outline">
                            <IconFileUpload aria-hidden className="size-4" /> Subir documento
                        </Button>
                    }
                >
                    <p className="px-2.5 py-2 text-xs font-medium text-muted">Elige una comunidad</p>
                    {communities.map(({ id, name }) => (
                        <MenuItem key={id} asChild>
                            <Link href={withCommunity('/documents/create', id)}>{name}</Link>
                        </MenuItem>
                    ))}
                </DropdownMenu>
            )}
            <DropdownMenu
                trigger={
                    <Button>
                        <IconPlus aria-hidden className="size-4" /> Crear
                    </Button>
                }
            >
                {items.map(({ label, href, icon: Symbol }) => (
                    <MenuItem key={label} asChild>
                        <Link href={href}>
                            <Symbol aria-hidden className="size-4 shrink-0 text-secondary" />
                            {label}
                        </Link>
                    </MenuItem>
                ))}
            </DropdownMenu>
        </div>
    );
}
