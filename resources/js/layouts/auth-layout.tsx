import { Head } from '@inertiajs/react';
import { IconBuildingCommunity } from '@tabler/icons-react';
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
        <main className="grid min-h-dvh grid-rows-[auto_1fr] bg-surface lg:grid-cols-[minmax(24rem,0.82fr)_1fr] lg:grid-rows-1">
            <Head title={title + ' · FincaFlow'} />
            <aside className="relative flex min-h-20 flex-col justify-between overflow-hidden bg-sidebar px-6 py-5 sm:px-10 lg:p-12 xl:p-14">
                <Brand />
                <div className="relative z-10 hidden max-w-md pb-20 lg:block">
                    <div className="mb-6 grid size-13 place-items-center rounded-xl border border-sidebar-line bg-sidebar-raised text-sidebar-active">
                        <IconBuildingCommunity aria-hidden className="size-7" stroke={1.5} />
                    </div>
                    <p className="text-4xl leading-tight font-semibold tracking-tight text-surface xl:text-5xl">
                        Gestión de comunidades de propietarios
                    </p>
                    <p className="mt-4 max-w-xs text-base leading-7 text-sidebar-ink">
                        El espacio de trabajo de tu gestoría.
                    </p>
                </div>
                <div
                    aria-hidden="true"
                    className="pointer-events-none absolute -right-36 -bottom-48 hidden size-[32rem] rotate-[-18deg] rounded-[5rem] border border-sidebar-line lg:block"
                >
                    <div className="absolute inset-12 rounded-[4rem] border border-sidebar-line" />
                    <div className="absolute inset-24 rounded-[3rem] border border-sidebar-line" />
                </div>
            </aside>

            <section aria-labelledby="auth-title" className="flex items-center justify-center px-6 py-10 sm:px-10">
                <div className="w-full max-w-[26rem]">
                    <h1 id="auth-title" className="text-3xl font-semibold tracking-tight sm:text-4xl">
                        {title}
                    </h1>
                    {description && <p className="mt-3 text-sm leading-6 text-muted">{description}</p>}
                    <div className="mt-8 grid gap-5">{children}</div>
                </div>
            </section>
        </main>
    );
}
