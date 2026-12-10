import { IconEye, IconEyeOff } from '@tabler/icons-react';
import { type ComponentProps, useState } from 'react';
import { Alert, Button, Field } from './ui/primitives';

export function AuthField({
    name,
    label,
    error,
    type,
    ...input
}: ComponentProps<'input'> & { name: string; label: string; error?: string }) {
    const [revealed, setRevealed] = useState(false);
    const isPassword = type === 'password';
    const describedBy = [input['aria-describedby'], error && name + '-error'].filter(Boolean).join(' ');

    return (
        <Field id={name} label={label} error={error}>
            <div className="relative">
                <input
                    {...input}
                    id={name}
                    name={name}
                    type={isPassword && revealed ? 'text' : type}
                    aria-invalid={Boolean(error)}
                    aria-describedby={describedBy || undefined}
                    className={'ui-field ' + (isPassword ? 'pr-12' : '')}
                />
                {isPassword && (
                    <button
                        type="button"
                        onClick={() => setRevealed(!revealed)}
                        aria-label={revealed ? 'Ocultar ' + label.toLowerCase() : 'Mostrar ' + label.toLowerCase()}
                        className="absolute inset-y-0 right-1 grid w-10 cursor-pointer place-items-center rounded-lg text-muted hover:text-ink"
                    >
                        {revealed ? (
                            <IconEyeOff aria-hidden className="size-4" />
                        ) : (
                            <IconEye aria-hidden className="size-4" />
                        )}
                    </button>
                )}
            </div>
        </Field>
    );
}

export function AuthSubmit({ processing, label, pending }: { processing: boolean; label: string; pending: string }) {
    return (
        <Button type="submit" className="w-full" busy={processing}>
            {processing ? pending : label}
        </Button>
    );
}

export function AuthStatus({ status }: { status?: string | null }) {
    return status ? <Alert>{status}</Alert> : null;
}
