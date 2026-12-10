import { Form, Link } from '@inertiajs/react';
import { AuthField, AuthSubmit } from '../../components/auth-form';
import { Alert } from '../../components/ui/primitives';
import AuthLayout from '../../layouts/auth-layout';

interface InvitationData {
    email: string;
    organization: string | null;
    token: string;
    mode: 'login' | 'register' | 'accept' | 'switch' | 'inactive';
}

export default function Invitation({ invitation }: { invitation: InvitationData | null }) {
    if (!invitation) {
        return (
            <AuthLayout
                title="Invitación no disponible"
                description="El enlace ha caducado, se ha cancelado o ya se ha utilizado."
            >
                <Link href="/" className="text-link">
                    Volver a FincaFlow
                </Link>
            </AuthLayout>
        );
    }
    const token = encodeURIComponent(invitation.token);
    return (
        <AuthLayout
            title="Aceptar invitación"
            description={
                invitation.organization
                    ? 'Te han invitado a ' + invitation.organization + '.'
                    : 'Te han invitado a crear una cuenta en FincaFlow.'
            }
        >
            <p className="text-sm break-all text-muted">
                Correo invitado: <strong className="text-ink">{invitation.email}</strong>
            </p>
            {invitation.mode === 'inactive' && (
                <Alert tone="warning">Esta cuenta está desactivada. Contacta con la administración.</Alert>
            )}
            {invitation.mode === 'login' && (
                <Link href={'/invitations/continue?token=' + token} className="ui-button ui-button-primary">
                    Iniciar sesión para aceptar
                </Link>
            )}
            {invitation.mode === 'switch' && (
                <>
                    <Alert tone="warning">
                        La sesión abierta corresponde a otra cuenta. Cierra sesión y vuelve a abrir el enlace del
                        correo.
                    </Alert>
                    <Form action="/logout" method="post">
                        {({ processing }) => (
                            <AuthSubmit processing={processing} label="Cerrar sesión" pending="Cerrando sesión…" />
                        )}
                    </Form>
                </>
            )}
            {(invitation.mode === 'accept' || invitation.mode === 'register') && (
                <Form
                    action={'/invitations/accept?token=' + token}
                    method="post"
                    className="grid gap-4"
                    noValidate
                    resetOnError={['password', 'password_confirmation']}
                >
                    {({ errors, processing }) => (
                        <>
                            {errors.invitation && <Alert tone="danger">{errors.invitation}</Alert>}
                            {invitation.mode === 'register' && (
                                <>
                                    <AuthField
                                        name="name"
                                        label="Nombre"
                                        autoComplete="name"
                                        required
                                        error={errors.name}
                                    />
                                    <AuthField
                                        name="password"
                                        label="Contraseña"
                                        type="password"
                                        autoComplete="new-password"
                                        required
                                        error={errors.password}
                                        aria-describedby="invitation-password-hint"
                                    />
                                    <p id="invitation-password-hint" className="-mt-2 text-sm text-muted">
                                        Usa al menos 12 caracteres.
                                    </p>
                                    <AuthField
                                        name="password_confirmation"
                                        label="Repite la contraseña"
                                        type="password"
                                        autoComplete="new-password"
                                        required
                                    />
                                </>
                            )}
                            <AuthSubmit
                                processing={processing}
                                label={invitation.mode === 'register' ? 'Crear cuenta y aceptar' : 'Aceptar invitación'}
                                pending="Aceptando invitación…"
                            />
                        </>
                    )}
                </Form>
            )}
        </AuthLayout>
    );
}
