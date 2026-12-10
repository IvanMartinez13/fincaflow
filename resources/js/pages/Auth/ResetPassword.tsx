import { Form, Link } from '@inertiajs/react';
import { AuthField, AuthStatus, AuthSubmit } from '../../components/auth-form';
import AuthLayout from '../../layouts/auth-layout';

interface Props {
    reset: { email: string; token: string } | null;
    status?: string | null;
}

export default function ResetPassword({ reset, status }: Props) {
    if (!reset) {
        return (
            <AuthLayout
                title="Enlace de recuperación no válido"
                description="Es posible que el enlace haya caducado o ya se haya utilizado."
            >
                <Link
                    href="/forgot-password"
                    className="text-sm font-medium text-emerald-800 underline underline-offset-4"
                >
                    Solicitar un enlace nuevo
                </Link>
            </AuthLayout>
        );
    }

    return (
        <AuthLayout title="Restablecer contraseña">
            <AuthStatus status={status} />
            <Form
                action="/reset-password"
                method="post"
                className="grid gap-4"
                noValidate
                resetOnError={['password', 'password_confirmation']}
            >
                {({ errors, processing }) => (
                    <>
                        <input type="hidden" name="token" value={reset.token} />
                        {errors.token && (
                            <p role="alert" className="text-sm text-red-700">
                                {errors.token}
                            </p>
                        )}
                        <AuthField
                            name="email"
                            label="Correo electrónico"
                            type="email"
                            autoComplete="username"
                            defaultValue={reset.email}
                            readOnly
                            error={errors.email}
                        />
                        <AuthField
                            name="password"
                            label="Nueva contraseña"
                            type="password"
                            autoComplete="new-password"
                            aria-describedby="password-hint"
                            required
                            error={errors.password}
                        />
                        <p id="password-hint" className="-mt-2 text-sm text-slate-600">
                            Usa al menos 12 caracteres.
                        </p>
                        <AuthField
                            name="password_confirmation"
                            label="Confirmar contraseña"
                            type="password"
                            autoComplete="new-password"
                            required
                            error={errors.password_confirmation}
                        />
                        <AuthSubmit
                            processing={processing}
                            label="Guardar contraseña"
                            pending="Guardando contraseña…"
                        />
                    </>
                )}
            </Form>
            <Link href="/forgot-password" className="text-sm font-medium text-emerald-800 underline underline-offset-4">
                Solicitar otro enlace
            </Link>
        </AuthLayout>
    );
}
