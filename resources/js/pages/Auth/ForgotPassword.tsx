import { Form, Link } from '@inertiajs/react';
import { AuthField, AuthStatus, AuthSubmit } from '../../components/auth-form';
import AuthLayout from '../../layouts/auth-layout';

export default function ForgotPassword({ status }: { status?: string | null }) {
    return (
        <AuthLayout
            title="Recuperar contraseña"
            description="Introduce el correo de tu cuenta para solicitar un enlace de recuperación."
        >
            <AuthStatus status={status} />
            <Form action="/forgot-password" method="post" className="grid gap-4" noValidate>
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
                        <AuthSubmit processing={processing} label="Solicitar enlace" pending="Solicitando enlace…" />
                    </>
                )}
            </Form>
            <Link href="/login" className="text-sm font-medium text-emerald-800 underline underline-offset-4">
                Volver al inicio de sesión
            </Link>
        </AuthLayout>
    );
}
