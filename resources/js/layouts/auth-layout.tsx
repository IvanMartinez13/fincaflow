import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';
import Brand from '../components/brand';

export default function AuthLayout({
    title,
    description,
    children,
}: {
    title: string;
    description?: string;
    children: ReactNode;
}) {
    return (
        <main className="grid min-h-dvh grid-rows-[auto_1fr] bg-canvas lg:grid-cols-[minmax(24rem,0.82fr)_1fr] lg:grid-rows-1">
            <Head title={title + ' · FincaFlow'} />
            <aside className="workspace-sidebar relative isolate flex min-h-17 flex-col justify-between overflow-hidden px-5 py-4 sm:px-10 lg:p-12 xl:p-14">
                <Brand />
                <div
                    aria-hidden
                    className="pointer-events-none absolute inset-0 -z-10 hidden bg-[radial-gradient(ellipse_at_bottom_right,#1b655b_0%,transparent_63%)] lg:block"
                >
                    <div className="absolute -right-36 -bottom-28 size-[34rem] rotate-[-18deg] rounded-[5rem] border border-sidebar-active/25">
                        <div className="absolute inset-10 rounded-[4rem] border border-sidebar-active/20" />
                        <div className="absolute inset-20 rounded-[3rem] border border-sidebar-active/20" />
                        <div className="absolute inset-30 rounded-[2rem] bg-sidebar-active/10" />
                    </div>
                </div>
                <div className="hidden max-w-xl pb-16 lg:block">
                    <p className="mb-4 text-sm font-semibold tracking-wide text-sidebar-active">
                        Administración de fincas
                    </p>
                    <p className="max-w-md text-4xl leading-[1.12] font-semibold tracking-tight text-surface xl:text-5xl">
                        El espacio de trabajo de tu gestoría
                    </p>
                </div>
            </aside>

            <section
                aria-labelledby="auth-title"
                className="grid items-start justify-items-center px-4 py-8 sm:px-9 sm:py-12 lg:items-center"
            >
                <div className="w-full max-w-[28rem] rounded-2xl border border-line bg-surface p-5 shadow-sm sm:p-8">
                    <h1
                        id="auth-title"
                        className="text-[1.75rem] font-semibold wrap-anywhere tracking-tight sm:text-3xl"
                    >
                        {title}
                    </h1>
                    {description && <p className="mt-2 text-sm leading-6 text-muted">{description}</p>}
                    <div className="mt-6 grid gap-5">{children}</div>
                </div>
            </section>
        </main>
    );
}
