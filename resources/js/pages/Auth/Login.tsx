import { Form, Link } from '@inertiajs/react';
import { AuthField, AuthStatus, AuthSubmit } from '../../components/auth-form';
import AuthLayout from '../../layouts/auth-layout';

export default function Login({ status }: { status?: string | null }) {
    return (
        <AuthLayout title="Iniciar sesión" description="Accede con el correo de tu cuenta de FincaFlow.">
            <AuthStatus status={status} />
            <Form action="/login" method="post" className="grid gap-4" noValidate resetOnError={['password']}>
                {({ errors, processing }) => (
                    <>
                        <AuthField
                            name="email"
                            label="Correo electrónico"
                            type="email"
                            autoComplete="username"
                            required
                            error={errors.email}
                        />
                        <AuthField
                            name="password"
                            label="Contraseña"
                            type="password"
                            autoComplete="current-password"
                            required
                            error={errors.password}
                        />
                        <div className="flex flex-wrap items-center justify-between gap-3 text-sm">
                            <label className="flex items-center gap-2 text-ink">
                                <input
                                    name="remember"
                                    value="true"
                                    type="checkbox"
                                    className="size-4 accent-secondary"
                                />
                                Recordarme
                            </label>
                            <Link href="/forgot-password" className="font-medium text-link">
                                ¿Olvidaste la contraseña?
                            </Link>
                        </div>
                        <AuthSubmit processing={processing} label="Iniciar sesión" pending="Iniciando sesión…" />
                    </>
                )}
            </Form>
        </AuthLayout>
    );
}
