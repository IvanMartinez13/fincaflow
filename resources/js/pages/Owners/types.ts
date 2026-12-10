export interface Owner {
    id: string;
    organization_id: string;
    owner_type: 'individual' | 'company';
    first_name: string | null;
    last_name: string | null;
    company_name: string | null;
    tax_id: string | null;
    email: string | null;
    phone: string | null;
    address: string | null;
    postal_code: string | null;
    city: string | null;
    province: string | null;
    country: string | null;
    preferred_language: string;
    status: 'active' | 'inactive' | 'archived';
    notes: string | null;
}
