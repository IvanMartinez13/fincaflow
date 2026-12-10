import type { ComponentProps } from 'react';

export function AuthField({
    name,
    label,
    error,
    ...input
}: ComponentProps<'input'> & { name: string; label: string; error?: string }) {
    return (
        <div className="grid gap-1.5">
            <label htmlFor={name} className="text-sm font-medium text-slate-800">
                {label}
            </label>
            <input
                {...input}
                id={name}
                name={name}
                aria-invalid={Boolean(error)}
                aria-describedby={error ? name + '-error' : input['aria-describedby']}
                className="min-w-0 rounded-lg border border-slate-300 bg-white px-3 py-2.5 text-base text-slate-900 outline-none focus-visible:border-emerald-700 focus-visible:ring-2 focus-visible:ring-emerald-700/25 read-only:bg-slate-50 aria-invalid:border-red-600"
            />
            {error && (
                <p id={name + '-error'} role="alert" className="text-sm text-red-700">
                    {error}
                </p>
            )}
        </div>
    );
}

export function AuthSubmit({ processing, label, pending }: { processing: boolean; label: string; pending: string }) {
    return (
        <button
            type="submit"
            disabled={processing}
            aria-busy={processing}
            className="w-full cursor-pointer rounded-lg bg-emerald-800 px-4 py-2.5 text-sm font-semibold text-white hover:bg-emerald-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-emerald-800 disabled:cursor-wait disabled:opacity-70"
        >
            {processing ? pending : label}
        </button>
    );
}

export function AuthStatus({ status }: { status?: string | null }) {
    return status ? (
        <p
            role="status"
            className="rounded-lg border border-emerald-200 bg-emerald-50 px-3 py-2 text-sm text-emerald-950"
        >
            {status}
        </p>
    ) : null;
}
