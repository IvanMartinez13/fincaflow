import { Link } from '@inertiajs/react';
import AuthLayout from '../layouts/auth-layout';

const errors: Record<number, { title: string; description: string }> = {
    403: { title: 'Acceso denegado', description: 'Vuelve a abrir la página e inténtalo de nuevo.' },
    404: { title: 'Página no encontrada', description: 'Comprueba la dirección o vuelve al inicio.' },
    429: { title: 'Demasiados intentos', description: 'Espera un minuto antes de volver a intentarlo.' },
};

export default function Error({ error }: { error: { status: number } }) {
    const { title, description } = errors[error.status] ?? {
        title: 'No se ha podido completar la solicitud',
        description: 'Vuelve a intentarlo en unos instantes.',
    };

    return (
        <AuthLayout title={title} description={description}>
            <Link href="/" className="text-sm font-medium text-emerald-800 underline underline-offset-4">
                Volver al inicio
            </Link>
        </AuthLayout>
    );
}
