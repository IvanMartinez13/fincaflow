import type { MembershipRole, MembershipStatus } from './organization';

export interface Paginated<T> {
    data: T[];
    prev_page_url: string | null;
    next_page_url: string | null;
}

export interface OrganizationRecord {
    id: string;
    name: string;
    slug: string;
    status: MembershipStatus;
    createdAt: string;
    updatedAt: string;
}

export interface Account {
    id: string;
    name: string;
    email: string;
    active: boolean;
    superadmin: boolean;
    createdAt: string;
    updatedAt: string;
}

export interface InvitationRecord {
    id: string;
    email: string;
    role: MembershipRole | null;
    status: 'pending' | 'accepted' | 'cancelled' | 'expired';
    expiresAt: string;
}

export function formatDate(date: string) {
    return new Intl.DateTimeFormat('es-ES', { dateStyle: 'medium', timeZone: 'Europe/Madrid' }).format(new Date(date));
}
