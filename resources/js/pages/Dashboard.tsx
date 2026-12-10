import { Form, Head } from '@inertiajs/react';
import { AuthStatus } from '../components/auth-form';

interface Props {
    userName: string;
    userEmail: string;
    status?: string | null;
}

export default function Dashboard({ userName, userEmail, status }: Props) {
    return (
        <div className="min-h-dvh bg-slate-100 text-slate-950">
            <Head title="Panel de control · FincaFlow" />
            <header className="border-b border-slate-200 bg-white">
                <div className="mx-auto flex max-w-5xl flex-wrap items-center justify-between gap-3 px-5 py-4 sm:px-8">
                    <span className="text-lg font-semibold">FincaFlow</span>
                    <Form action="/logout" method="post">
                        {({ processing }) => (
                            <button
                                type="submit"
                                disabled={processing}
                                aria-busy={processing}
                                className="cursor-pointer rounded-lg border border-slate-300 px-3 py-2 text-sm font-medium hover:bg-slate-100 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-800 disabled:cursor-wait"
                            >
                                {processing ? 'Cerrando sesión…' : 'Cerrar sesión'}
                            </button>
                        )}
                    </Form>
                </div>
            </header>
            <main className="mx-auto max-w-5xl px-5 py-8 sm:px-8 sm:py-12">
                <h1 className="text-3xl font-semibold tracking-tight">Panel de control</h1>
                {status && (
                    <div className="mt-4">
                        <AuthStatus status={status} />
                    </div>
                )}
                <section className="mt-6 rounded-2xl border border-slate-200 bg-white p-6 shadow-sm">
                    <h2 className="text-lg font-semibold break-words">Hola, {userName}</h2>
                    <p className="mt-1 text-sm break-words text-slate-600">{userEmail}</p>
                </section>
            </main>
        </div>
    );
}
