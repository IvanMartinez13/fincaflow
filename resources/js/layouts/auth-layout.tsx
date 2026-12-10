import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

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
        <main className="grid min-h-dvh place-items-center bg-slate-100 px-4 py-10 text-slate-950">
            <Head title={title + ' · FincaFlow'} />
            <div className="w-full max-w-md">
                <div className="mb-6 flex items-center justify-center gap-2.5 text-lg font-semibold">
                    <span
                        aria-hidden="true"
                        className="grid size-9 place-items-center rounded-lg bg-emerald-800 text-sm font-bold text-white"
                    >
                        FF
                    </span>
                    FincaFlow
                </div>
                <section
                    aria-labelledby="auth-title"
                    className="rounded-2xl border border-slate-200 bg-white p-6 shadow-sm sm:p-8"
                >
                    <h1 id="auth-title" className="text-2xl font-semibold tracking-tight">
                        {title}
                    </h1>
                    {description && <p className="mt-2 text-sm leading-6 text-slate-600">{description}</p>}
                    <div className="mt-6 grid gap-5">{children}</div>
                </section>
            </div>
        </main>
    );
}
