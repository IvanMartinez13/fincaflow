import { Head, Link, usePage } from '@inertiajs/react';
import {
    IconBuilding,
    IconBuildingCommunity,
    IconCheck,
    IconChevronDown,
    IconDoor,
    IconFiles,
    IconLayoutDashboard,
    IconLogout,
    IconMenu2,
    IconLayoutSidebarLeftCollapse,
    IconLayoutSidebarLeftExpand,
    IconShieldCheck,
    IconTool,
    IconUser,
    IconUsers,
} from '@tabler/icons-react';
import { type ReactNode, useEffect, useState } from 'react';
import { Toaster, toast } from 'sonner';
import Brand from '../components/brand';
import { DropdownMenu, MenuItem, MenuSeparator, Sheet } from '../components/ui/overlays';
import { Breadcrumbs } from '../components/ui/primitives';
import { type Workspace, roleLabels } from '../types/organization';

const titles: Record<string, string> = {
    Dashboard: 'Panel principal',
    'Communities/Index': 'Comunidades',
    'Communities/Form': 'Comunidad',
    'Communities/Show': 'Comunidad',
    'Properties/Index': 'Inmuebles',
    'Properties/Form': 'Inmueble',
    'Properties/Show': 'Inmueble',
    'Properties/OwnershipForm': 'Titularidad',
    'Owners/Index': 'Propietarios',
    'Owners/Form': 'Propietario',
    'Owners/Show': 'Propietario',
    'Incidents/Index': 'Incidencias',
    'Incidents/Form': 'Incidencia',
    'Incidents/Show': 'Incidencia',
    'Documents/Index': 'Documentos',
    'Documents/Form': 'Documento',
    'Documents/Show': 'Documento',
    'Organizations/Select': 'Organizaciones',
    'Organizations/Members': 'Equipo',
    'Organizations/Invitations': 'Invitaciones',
};

const modulePaths: Record<string, { label: string; href: string }> = {
    Communities: { label: 'Comunidades', href: '/communities' },
    Properties: { label: 'Inmuebles', href: '/properties' },
    Owners: { label: 'Propietarios', href: '/owners' },
    Incidents: { label: 'Incidencias', href: '/incidents' },
    Documents: { label: 'Documentos', href: '/documents' },
};

function OrganizationMenu({
    workspace,
    compact,
    close,
}: {
    workspace: Workspace;
    compact: boolean;
    close: () => void;
}) {
    const { active, organizations } = workspace;

    return (
        <DropdownMenu
            align="start"
            trigger={
                <button
                    type="button"
                    aria-label="Cambiar organización activa"
                    title="Cambiar organización activa"
                    className={
                        'flex min-h-12 w-full cursor-pointer items-center gap-2.5 rounded-lg border border-sidebar-line bg-sidebar-raised px-2.5 text-left text-surface hover:border-sidebar-muted ' +
                        (compact ? 'justify-center' : '')
                    }
                >
                    <span className="grid size-8 shrink-0 place-items-center rounded-md bg-sidebar/60 text-sidebar-active">
                        <IconBuilding aria-hidden className="size-4.5" />
                    </span>
                    {!compact && (
                        <>
                            <span className="min-w-0 flex-1">
                                <span className="block truncate text-xs text-sidebar-muted">
                                    {active ? roleLabels[active.role] : 'Organización'}
                                </span>
                                <span className="block truncate text-sm font-semibold">
                                    {active?.name ?? 'Seleccionar'}
                                </span>
                            </span>
                            <IconChevronDown aria-hidden className="size-4 shrink-0 text-sidebar-muted" />
                        </>
                    )}
                </button>
            }
        >
            <p className="px-2.5 py-2 text-xs font-semibold text-muted">Tus organizaciones</p>
            {organizations.length === 0 && <p className="px-2.5 pb-2 text-sm text-muted">Sin organizaciones activas</p>}
            {organizations.map(({ slug, name, role }) => (
                <MenuItem key={slug} asChild onSelect={close}>
                    <Link href="/active-organization" method="post" as="button" data={{ slug }}>
                        <IconBuilding aria-hidden className="size-4 shrink-0" />
                        <span className="min-w-0 flex-1 wrap-break-word">
                            {name}
                            <span className="block text-xs text-muted">{roleLabels[role]}</span>
                        </span>
                        {active?.slug === slug && (
                            <IconCheck aria-label="Activa" className="size-4 shrink-0 text-secondary" />
                        )}
                    </Link>
                </MenuItem>
            ))}
            <MenuSeparator />
            <MenuItem asChild onSelect={close}>
                <Link href="/organizations">Ver organizaciones</Link>
            </MenuItem>
        </DropdownMenu>
    );
}

export function UserMenu({
    workspace,
    compact = false,
    inSidebar = false,
    adminArea = false,
    close,
}: {
    workspace: Pick<Workspace, 'userName' | 'userEmail'>;
    compact?: boolean;
    inSidebar?: boolean;
    adminArea?: boolean;
    close?: () => void;
}) {
    const { platformAdmin } = usePage<{ platformAdmin?: { name: string; email: string } | null }>().props;
    return (
        <DropdownMenu
            side={inSidebar ? 'top' : 'bottom'}
            align={inSidebar ? 'start' : 'end'}
            trigger={
                <button
                    type="button"
                    aria-label="Menú de usuario"
                    title="Menú de usuario"
                    className={
                        inSidebar
                            ? 'flex min-h-11 w-full cursor-pointer items-center gap-2.5 rounded-lg p-2 text-sidebar-ink hover:bg-sidebar-raised'
                            : 'flex min-h-10 cursor-pointer items-center gap-2 rounded-lg px-1.5 text-ink hover:bg-canvas sm:px-2'
                    }
                >
                    <span
                        className={
                            'grid size-8 shrink-0 place-items-center rounded-full ' +
                            (inSidebar ? 'bg-sidebar-line text-surface' : 'bg-primary-soft text-secondary')
                        }
                    >
                        <IconUser aria-hidden className="size-4" />
                    </span>
                    {!compact && (
                        <span
                            className={'max-w-40 truncate text-sm font-medium ' + (inSidebar ? '' : 'hidden sm:inline')}
                        >
                            {workspace.userName}
                        </span>
                    )}
                    {!compact && <IconChevronDown aria-hidden className="size-4 shrink-0" />}
                </button>
            }
        >
            <div className="max-w-70 px-2.5 py-2">
                <p className="text-sm font-semibold wrap-break-word">{workspace.userName}</p>
                <p className="text-xs wrap-break-word text-muted">{workspace.userEmail}</p>
            </div>
            <MenuSeparator />
            {platformAdmin && (
                <MenuItem asChild onSelect={close}>
                    <Link href={adminArea ? '/dashboard' : '/admin'}>
                        <IconShieldCheck aria-hidden className="size-4" />
                        {adminArea ? 'Espacio de trabajo' : 'Administración global'}
                    </Link>
                </MenuItem>
            )}
            <MenuItem asChild onSelect={close}>
                <Link href="/logout" method="post" as="button">
                    <IconLogout aria-hidden className="size-4" />
                    Cerrar sesión
                </Link>
            </MenuItem>
        </DropdownMenu>
    );
}

function Sidebar({
    workspace,
    component,
    compact = false,
    close = () => undefined,
}: {
    workspace: Workspace;
    component: string;
    compact?: boolean;
    close?: () => void;
}) {
    const memberPath = workspace.active && '/organizations/' + encodeURIComponent(workspace.active.slug) + '/members';
    const item = (label: string, href: string, current: boolean, Icon: typeof IconUsers) => (
        <Link
            href={href}
            onClick={close}
            title={compact ? label : undefined}
            aria-current={current ? 'page' : undefined}
            className={
                'workspace-nav-item ' +
                (compact ? 'justify-center' : '') +
                (current
                    ? ' bg-sidebar-raised text-sidebar-active'
                    : ' text-sidebar-ink hover:bg-sidebar-raised hover:text-surface')
            }
        >
            <Icon aria-hidden stroke={1.7} className="size-5 shrink-0" />
            <span className={compact ? 'sr-only' : undefined}>{label}</span>
        </Link>
    );
    return (
        <div className="workspace-sidebar flex h-full flex-col text-sidebar-ink">
            <div className={'flex h-16 shrink-0 items-center ' + (compact ? 'justify-center' : 'px-5')}>
                <Link href="/dashboard" onClick={close}>
                    <Brand compact={compact} />
                </Link>
            </div>
            <div className={'px-3 ' + (compact ? 'pt-3' : 'pt-4')}>
                <OrganizationMenu workspace={workspace} compact={compact} close={close} />
            </div>
            <nav
                aria-label="Navegación principal"
                className="mt-5 min-h-0 flex-1 space-y-0.5 overflow-y-auto px-3 pb-3"
            >
                {item('Panel principal', '/dashboard', component === 'Dashboard', IconLayoutDashboard)}
                {workspace.active && (
                    <>
                        <p
                            className={
                                compact
                                    ? 'sr-only'
                                    : 'px-3 pt-4 pb-1 text-[0.6875rem] font-semibold tracking-wide text-sidebar-muted'
                            }
                        >
                            Gestión de fincas
                        </p>
                        {item(
                            'Comunidades',
                            '/communities',
                            component.startsWith('Communities/'),
                            IconBuildingCommunity,
                        )}
                        {item('Inmuebles', '/properties', component.startsWith('Properties/'), IconDoor)}
                        {workspace.canViewOwners &&
                            item('Propietarios', '/owners', component.startsWith('Owners/'), IconUsers)}
                        {item('Incidencias', '/incidents', component.startsWith('Incidents/'), IconTool)}
                        {item('Documentos', '/documents', component.startsWith('Documents/'), IconFiles)}
                    </>
                )}
                {workspace.canViewMembers && memberPath && (
                    <div className="mt-4 border-t border-sidebar-line pt-3">
                        {item(
                            'Equipo',
                            memberPath,
                            ['Organizations/Members', 'Organizations/Invitations'].includes(component),
                            IconUsers,
                        )}
                    </div>
                )}
            </nav>
            <div className="border-t border-sidebar-line px-3 py-3 lg:hidden">
                <UserMenu workspace={workspace} compact={compact} inSidebar close={close} />
            </div>
        </div>
    );
}

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<{ workspace: Workspace; status?: string | null }>();
    const { workspace, status } = page.props;
    const title = titles[page.component] ?? 'Espacio de trabajo';
    const module = modulePaths[page.component.split('/')[0]];
    const memberPath = workspace.active && '/organizations/' + encodeURIComponent(workspace.active.slug) + '/members';
    const parent =
        module && module.label !== title
            ? module
            : page.component === 'Organizations/Invitations' && memberPath
              ? { label: 'Equipo', href: memberPath }
              : null;
    const crumbs =
        page.component === 'Dashboard'
            ? [{ label: title }]
            : [{ label: 'Panel principal', href: '/dashboard' }, ...(parent ? [parent] : []), { label: title }];
    const [compact, setCompact] = useState(false);
    useEffect(() => setCompact(window.localStorage.getItem('fincaflow-sidebar') === 'compact'), []);
    const [mobileOpen, setMobileOpen] = useState(false);

    useEffect(() => {
        if (status) toast.info(status, { id: status });
    }, [status, page.url]);

    useEffect(() => {
        const desktop = window.matchMedia('(min-width: 64rem)');
        const closeOnDesktop = (event: MediaQueryListEvent) => {
            if (event.matches) setMobileOpen(false);
        };
        desktop.addEventListener('change', closeOnDesktop);
        return () => desktop.removeEventListener('change', closeOnDesktop);
    }, []);

    return (
        <div className="min-h-dvh bg-canvas">
            <Head title={title + ' · FincaFlow'} />
            <a
                href="#contenido"
                className="sr-only z-[60] rounded bg-surface px-4 py-2 focus:not-sr-only focus:fixed focus:top-2 focus:left-2"
            >
                Saltar al contenido
            </a>
            <Toaster
                position="bottom-right"
                containerAriaLabel="Notificaciones"
                closeButton
                toastOptions={{ closeButtonAriaLabel: 'Cerrar aviso', className: 'workspace-toast' }}
            />
            <aside className={'fixed inset-y-0 left-0 hidden lg:block ' + (compact ? 'w-[4.5rem]' : 'w-[14.5rem]')}>
                <Sidebar workspace={workspace} component={page.component} compact={compact} />
            </aside>

            <div className={compact ? 'lg:pl-[4.5rem]' : 'lg:pl-[14.5rem]'}>
                <header className="workspace-header">
                    <Sheet
                        open={mobileOpen}
                        onOpenChange={setMobileOpen}
                        trigger={
                            <button
                                type="button"
                                aria-label="Abrir menú"
                                className="grid size-10 shrink-0 cursor-pointer place-items-center rounded-lg hover:bg-canvas lg:hidden"
                            >
                                <IconMenu2 aria-hidden className="size-5" />
                            </button>
                        }
                    >
                        <Sidebar workspace={workspace} component={page.component} close={() => setMobileOpen(false)} />
                    </Sheet>
                    <button
                        type="button"
                        onClick={() => {
                            window.localStorage.setItem('fincaflow-sidebar', compact ? 'expanded' : 'compact');
                            setCompact(!compact);
                        }}
                        aria-label={compact ? 'Expandir barra lateral' : 'Contraer barra lateral'}
                        aria-expanded={!compact}
                        title={compact ? 'Expandir barra lateral' : 'Contraer barra lateral'}
                        className="hidden size-10 shrink-0 cursor-pointer place-items-center rounded-lg text-muted hover:bg-canvas hover:text-ink lg:grid"
                    >
                        {compact ? (
                            <IconLayoutSidebarLeftExpand aria-hidden className="size-5" />
                        ) : (
                            <IconLayoutSidebarLeftCollapse aria-hidden className="size-5" />
                        )}
                    </button>
                    <Breadcrumbs items={crumbs} />
                    <UserMenu workspace={workspace} />
                </header>
                <main id="contenido" tabIndex={-1} className="workspace-main">
                    {children}
                </main>
            </div>
        </div>
    );
}
