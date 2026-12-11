import { Link } from '@inertiajs/react';
import { IconArrowUpRight, IconBuilding, IconSwitchHorizontal, IconUser, IconUsers } from '@tabler/icons-react';
import { Badge, Card, EmptyState, PageHeader } from '../components/ui/primitives';
import { type OrganizationOption, roleLabels } from '../types/organization';

interface Props {
    communityCount: number | null;
    propertyCount: number;
    ownerCount: number;
    documentCount: number;
    incidentCount: number;
    openIncidentCount: number;
    userName: string;
    userEmail: string;
    organization: (OrganizationOption & { canViewMembers: boolean }) | null;
}

export default function Dashboard({
    userName,
    userEmail,
    organization,
    communityCount,
    propertyCount,
    ownerCount,
    documentCount,
    incidentCount,
    openIncidentCount,
}: Props) {
    return (
        <>
            <PageHeader
                title="Panel principal"
                description={'Hola, ' + userName + '.'}
                actions={
                    organization && (
                        <Link href="/organizations" className="ui-button ui-button-outline">
                            <IconSwitchHorizontal aria-hidden className="size-4" />
                            Cambiar de organización
                        </Link>
                    )
                }
            />
            {organization ? (
                <div className="grid gap-5 xl:grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)]">
                    <Card className="p-5 sm:p-6">
                        <div className="flex items-start gap-4">
                            <span className="grid size-11 shrink-0 place-items-center rounded-lg bg-primary-soft text-secondary">
                                <IconBuilding aria-hidden className="size-5" />
                            </span>
                            <div className="min-w-0">
                                <h2 className="text-sm font-medium text-muted">Organización activa</h2>
                                <p className="mt-1 text-xl font-semibold wrap-break-word tracking-tight">
                                    {organization.name}
                                </p>
                            </div>
                        </div>
                        <dl className="mt-5 grid grid-cols-2 gap-3 border-t border-line pt-4 text-sm">
                            <div>
                                <dt className="mb-1.5 text-muted">Tu rol</dt>
                                <dd>
                                    <Badge>{roleLabels[organization.role]}</Badge>
                                </dd>
                            </div>
                            <div>
                                <dt className="mb-1.5 text-muted">Estado</dt>
                                <dd>
                                    <Badge tone="success">Activa</Badge>
                                </dd>
                            </div>
                        </dl>
                    </Card>
                    <Card className="p-5 sm:p-6">
                        <div className="flex items-start gap-4">
                            <span className="grid size-11 shrink-0 place-items-center rounded-lg bg-canvas text-muted">
                                <IconUser aria-hidden className="size-5" />
                            </span>
                            <div className="min-w-0">
                                <h2 className="text-sm font-medium text-muted">Tu cuenta</h2>
                                <p className="mt-1 text-lg font-semibold wrap-break-word">{userName}</p>
                                <p className="mt-0.5 text-sm wrap-break-word text-muted">{userEmail}</p>
                            </div>
                        </div>
                    </Card>
                    <Card className="p-5 sm:p-6 xl:col-span-2">
                        <h2 className="text-sm text-muted">Comunidades accesibles</h2>
                        <p className="mt-1 text-2xl font-semibold">{communityCount}</p>
                        <Link className="text-link" href="/communities">
                            Ver comunidades
                        </Link>
                    </Card>
                    <Card className="p-5 sm:p-6 xl:col-span-2">
                        <h2 className="text-sm text-muted">Inmuebles accesibles</h2>
                        <p className="mt-1 text-2xl font-semibold">{propertyCount}</p>
                        <Link className="text-link" href="/properties">
                            Ver inmuebles
                        </Link>
                    </Card>
                    <Card className="p-5 sm:p-6 xl:col-span-2">
                        <h2 className="text-sm text-muted">Incidencias accesibles</h2>
                        <p className="mt-1 text-2xl font-semibold">{incidentCount}</p>
                        <p className="mb-1 text-sm text-muted">{openIncidentCount} abiertas o pendientes</p>
                        <Link className="text-link" href="/incidents">
                            Ver incidencias
                        </Link>
                    </Card>
                    {organization && (organization.role === 'owner' || organization.role === 'admin') && (
                        <Card className="p-5 sm:p-6 xl:col-span-2">
                            <h2 className="text-sm text-muted">Propietarios</h2>
                            <p className="mt-1 text-2xl font-semibold">{ownerCount}</p>
                            <Link className="text-link" href="/owners">
                                Ver propietarios
                            </Link>
                        </Card>
                    )}
                    <Card className="p-5 sm:p-6 xl:col-span-2">
                        <h2 className="text-sm text-muted">Documentos accesibles</h2>
                        <p className="mt-1 text-2xl font-semibold">{documentCount}</p>
                        <Link className="text-link" href="/documents">
                            Ver documentos
                        </Link>
                    </Card>
                    {organization.canViewMembers && (
                        <Card className="p-5 sm:p-6 xl:col-span-2">
                            <h2 className="mb-4 text-base font-semibold">Equipo</h2>
                            <Link
                                href={'/organizations/' + encodeURIComponent(organization.slug) + '/members'}
                                className="flex items-center gap-3 rounded-lg border border-line p-3 hover:bg-canvas sm:max-w-sm"
                            >
                                <IconUsers aria-hidden className="size-5 text-secondary" />
                                <span className="flex-1 text-sm font-medium">Ver miembros de la gestoría</span>
                                <IconArrowUpRight aria-hidden className="size-4 text-muted" />
                            </Link>
                        </Card>
                    )}
                </div>
            ) : (
                <EmptyState
                    icon={<IconBuilding aria-hidden className="size-6" />}
                    title="Aún no tienes organizaciones"
                    description="Contacta con la persona que administra tu cuenta para solicitar acceso a una gestoría."
                    action={
                        <Link href="/organizations" className="ui-button ui-button-outline">
                            Ver organizaciones
                        </Link>
                    }
                />
            )}
        </>
    );
}
