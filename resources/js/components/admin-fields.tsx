import { Link } from '@inertiajs/react';
import type { ComponentProps } from 'react';
import { type MembershipRole, roleLabels } from '../types/organization';
import { Badge, Field, Select } from './ui/primitives';

export function TextField({
    name,
    label,
    error,
    ...props
}: ComponentProps<'input'> & { name: string; label: string; error?: string }) {
    return (
        <Field id={props.id ?? name} label={label} error={error}>
            <input
                {...props}
                id={props.id ?? name}
                name={name}
                className="ui-field"
                aria-invalid={Boolean(error)}
                aria-describedby={error ? (props.id ?? name) + '-error' : props['aria-describedby']}
            />
        </Field>
    );
}

export function RoleSelect({
    id,
    initial,
    all = true,
    filter = false,
    error,
}: {
    id: string;
    initial?: MembershipRole | null;
    all?: boolean;
    filter?: boolean;
    error?: string;
}) {
    return (
        <Field id={id} label="Rol" error={error}>
            <Select
                id={id}
                name="role"
                defaultValue={initial ?? (filter ? '' : 'employee')}
                aria-invalid={Boolean(error)}
                aria-describedby={error ? id + '-error' : undefined}
            >
                {filter && <option value="">Todos los roles</option>}
                {(Object.keys(roleLabels) as MembershipRole[])
                    .filter((role) => all || role === 'manager' || role === 'employee')
                    .map((role) => (
                        <option key={role} value={role}>
                            {roleLabels[role]}
                        </option>
                    ))}
            </Select>
        </Field>
    );
}

export function StatusSelect({
    id,
    initial,
    error,
    filter = false,
}: {
    id: string;
    initial?: string | null;
    error?: string;
    filter?: boolean;
}) {
    return (
        <Field id={id} label="Estado" error={error}>
            <Select
                id={id}
                name="status"
                defaultValue={initial ?? (filter ? '' : 'active')}
                aria-invalid={Boolean(error)}
                aria-describedby={error ? id + '-error' : undefined}
            >
                {filter && <option value="">Todos los estados</option>}
                <option value="active">Activo</option>
                <option value="inactive">Inactivo</option>
            </Select>
        </Field>
    );
}

export function StatusBadge({ active }: { active: boolean }) {
    return <Badge tone={active ? 'success' : 'neutral'}>{active ? 'Activo' : 'Inactivo'}</Badge>;
}

export function FilterActions({ reset }: { reset: string }) {
    return (
        <div className="flex items-center gap-2">
            <button type="submit" className="ui-button ui-button-outline">
                Filtrar
            </button>
            <Link href={reset} className="ui-button">
                Limpiar
            </Link>
        </div>
    );
}
