import { Head, Link, usePage } from '@inertiajs/react';
import {
    IconBuilding,
    IconLayoutDashboard,
    IconMail,
    IconMenu2,
    IconShieldCheck,
    IconSwitchHorizontal,
    IconUsers,
} from '@tabler/icons-react';
import { type ReactNode, useEffect, useState } from 'react';
import { Toaster, toast } from 'sonner';
import Brand from '../components/brand';
import { Sheet } from '../components/ui/overlays';
import { Breadcrumbs } from '../components/ui/primitives';
import { UserMenu } from './app-layout';

const titles: Record<string, string> = {
    'Admin/Dashboard': 'Administración global',
    'Admin/Organizations': 'Organizaciones',
    'Admin/Organization': 'Detalle de organización',
    'Admin/OrganizationForm': 'Datos de la organización',
    'Admin/Users': 'Usuarios',
    'Admin/User': 'Cuenta de usuario',
    'Admin/Invitations': 'Invitaciones',
};

const sections = [
    { href: '/admin', label: 'Resumen', icon: IconLayoutDashboard },
    { href: '/admin/organizations', label: 'Organizaciones', icon: IconBuilding },
    { href: '/admin/users', label: 'Usuarios', icon: IconUsers },
    { href: '/admin/invitations', label: 'Invitaciones', icon: IconMail },
];

export default function AdminLayout({ children }: { children: ReactNode }) {
    const page = usePage<{ platformAdmin: { name: string; email: string }; status?: string | null }>();
    const { platformAdmin, status } = page.props;
    const [open, setOpen] = useState(false);
    const title = titles[page.component];
    const account = { userName: platformAdmin.name, userEmail: platformAdmin.email };

    useEffect(() => {
        if (status) toast.info(status, { id: status });
    }, [status, page.url]);
    useEffect(() => {
        const desktop = window.matchMedia('(min-width: 64rem)');
        const closeOnDesktop = (event: MediaQueryListEvent) => {
            if (event.matches) setOpen(false);
        };
        desktop.addEventListener('change', closeOnDesktop);
        return () => desktop.removeEventListener('change', closeOnDesktop);
    }, []);

    const navigation = (
        <div className="workspace-sidebar flex h-full flex-col px-3 text-sidebar-ink">
            <div className="flex h-16 items-center px-2">
                <Link href="/admin" onClick={() => setOpen(false)}>
                    <Brand />
                </Link>
            </div>
            <div className="my-4 flex items-center gap-2 rounded-lg border border-sidebar-line bg-sidebar-raised px-3 py-2.5 text-sm font-medium text-sidebar-active">
                <IconShieldCheck aria-hidden className="size-5" /> Administración global
            </div>
            <nav aria-label="Administración" className="min-h-0 flex-1 space-y-1 overflow-y-auto">
                {sections.map(({ href, label, icon: Icon }) => {
                    const active = href === '/admin' ? page.component === 'Admin/Dashboard' : page.url.startsWith(href);
                    return (
                        <Link
                            key={href}
                            href={href}
                            aria-current={active ? 'page' : undefined}
                            onClick={() => setOpen(false)}
                            className={
                                'workspace-nav-item ' +
                                (active
                                    ? 'bg-sidebar-raised text-sidebar-active'
                                    : 'hover:bg-sidebar-raised hover:text-surface')
                            }
                        >
                            <Icon aria-hidden className="size-5" /> {label}
                        </Link>
                    );
                })}
            </nav>
            <Link
                href="/dashboard"
                className="my-2 flex min-h-11 items-center gap-3 rounded-lg px-3 text-sm font-medium hover:bg-sidebar-raised"
            >
                <IconSwitchHorizontal aria-hidden className="size-5" /> Espacio de trabajo
            </Link>
            <div className="border-t border-sidebar-line py-3 lg:hidden">
                <UserMenu workspace={account} adminArea inSidebar />
            </div>
        </div>
    );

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
            <aside className="fixed inset-y-0 left-0 hidden w-[14.5rem] lg:block">{navigation}</aside>
            <div className="lg:pl-[14.5rem]">
                <header className="workspace-header">
                    <Sheet
                        open={open}
                        onOpenChange={setOpen}
                        trigger={
                            <button
                                type="button"
                                aria-label="Abrir menú de administración"
                                className="grid size-10 shrink-0 cursor-pointer place-items-center rounded-lg hover:bg-canvas lg:hidden"
                            >
                                <IconMenu2 aria-hidden className="size-5" />
                            </button>
                        }
                    >
                        {navigation}
                    </Sheet>
                    <Breadcrumbs
                        items={
                            page.component === 'Admin/Dashboard'
                                ? [{ label: title }]
                                : [
                                      { label: 'Administración', href: '/admin' },
                                      ...sections
                                          .filter(
                                              (section) =>
                                                  section.href !== '/admin' && page.url.startsWith(section.href + '/'),
                                          )
                                          .map(({ label, href }) => ({ label, href })),
                                      { label: title },
                                  ]
                        }
                    />
                    <UserMenu workspace={account} adminArea />
                </header>
                <main id="contenido" tabIndex={-1} className="workspace-main">
                    {children}
                </main>
            </div>
        </div>
    );
}
