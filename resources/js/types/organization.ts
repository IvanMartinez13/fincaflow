export type MembershipRole = 'owner' | 'admin' | 'manager' | 'employee';
export type MembershipStatus = 'active' | 'inactive';

export interface OrganizationSummary {
    name: string;
    slug: string;
}

export interface OrganizationOption extends OrganizationSummary {
    role: MembershipRole;
}

export const roleLabels: Record<MembershipRole, string> = {
    owner: 'Titular',
    admin: 'Administrador',
    manager: 'Gestor',
    employee: 'Empleado',
};

export interface Workspace {
    userName: string;
    userEmail: string;
    organizations: OrganizationOption[];
    active: OrganizationOption | null;
    canViewMembers: boolean;
    canManageOwners: boolean;
    canViewOwners: boolean;
}
