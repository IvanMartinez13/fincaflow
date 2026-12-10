export interface Community {
    id: string;
    name: string;
    code: string;
    tax_id: string | null;
    address: string;
    postal_code: string;
    city: string;
    province: string;
    country: string;
    email: string | null;
    phone: string | null;
    management_start_date: string | null;
    management_end_date: string | null;
    notes: string | null;
    status: 'active' | 'inactive' | 'archived';
}
