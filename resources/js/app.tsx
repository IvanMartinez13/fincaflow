import '@fontsource-variable/inter';
import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';
import AdminLayout from './layouts/admin-layout';
import AppLayout from './layouts/app-layout';

void createInertiaApp({
    serverHead: true,
    layout: (name) => {
        if (name.startsWith('Admin/')) return AdminLayout;
        return name === 'Dashboard' ||
            name.startsWith('Organizations/') ||
            name.startsWith('Communities/') ||
            name.startsWith('Properties/') ||
            name.startsWith('Owners/') ||
            name.startsWith('Incidents/') ||
            name.startsWith('Documents/')
            ? AppLayout
            : undefined;
    },
    progress: {
        color: 'var(--color-primary)',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
