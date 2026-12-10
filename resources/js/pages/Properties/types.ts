export interface Property {
    id: string;
    organization_id: string;
    community_id: string;
    reference: string;
    property_type: string;
    name: string | null;
    block: string | null;
    staircase: string | null;
    floor: string | null;
    door: string | null;
    cadastral_reference: string | null;
    built_area: string | null;
    usable_area: string | null;
    participation_coefficient: string | null;
    status: string;
    notes: string | null;
    community?: { name: string };
}
