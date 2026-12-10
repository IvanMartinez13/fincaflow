import { Form } from '@inertiajs/react';
import { IconBuilding, IconCheck } from '@tabler/icons-react';
import { Badge, Button, Card, EmptyState, Field, PageHeader, Select } from '../../components/ui/primitives';
import { type OrganizationOption, roleLabels } from '../../types/organization';

interface Props {
    organizations: OrganizationOption[];
    activeSlug: string | null;
}

export default function SelectOrganization({ organizations, activeSlug }: Props) {
    return (
        <>
            <PageHeader title="Organizaciones" description="Elige la gestoría en la que quieres trabajar." />
            {organizations.length === 0 ? (
                <EmptyState
                    icon={<IconBuilding aria-hidden className="size-6" />}
                    title="Aún no tienes organizaciones"
                    description="Contacta con la persona que administra tu cuenta para solicitar acceso a una gestoría."
                />
            ) : (
                <div className="grid items-start gap-5 xl:grid-cols-[minmax(18rem,0.8fr)_minmax(0,1.2fr)]">
                    <Card className="p-5 sm:p-6">
                        <h2 className="mb-4 text-base font-semibold">Cambiar de organización</h2>
                        <Form action="/active-organization" method="post" className="grid gap-4" noValidate>
                            {({ errors, processing }) => (
                                <>
                                    <Field id="organization" label="Gestoría" error={errors.slug}>
                                        <Select
                                            id="organization"
                                            name="slug"
                                            defaultValue={activeSlug ?? ''}
                                            required
                                            aria-invalid={Boolean(errors.slug)}
                                            aria-describedby={errors.slug ? 'organization-error' : undefined}
                                        >
                                            <option value="" disabled>
                                                Elige una organización
                                            </option>
                                            {organizations.map(({ slug, name }) => (
                                                <option key={slug} value={slug}>
                                                    {name}
                                                </option>
                                            ))}
                                        </Select>
                                    </Field>
                                    <Button type="submit" busy={processing}>
                                        {processing ? 'Abriendo organización…' : 'Abrir organización'}
                                    </Button>
                                </>
                            )}
                        </Form>
                    </Card>
                    <Card>
                        <h2 className="border-b border-line px-5 py-4 text-base font-semibold">Tus organizaciones</h2>
                        <ul className="divide-y divide-line">
                            {organizations.map(({ slug, name, role }) => (
                                <li key={slug} className="flex items-center gap-3 px-5 py-4">
                                    <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-primary-soft text-secondary">
                                        <IconBuilding aria-hidden className="size-4" />
                                    </span>
                                    <div className="min-w-0 flex-1">
                                        <p className="text-sm font-semibold wrap-break-word">{name}</p>
                                        <p className="mt-0.5 text-xs text-muted">{roleLabels[role]}</p>
                                    </div>
                                    {activeSlug === slug && (
                                        <Badge tone="success">
                                            <IconCheck aria-hidden className="size-3" />
                                            Activa
                                        </Badge>
                                    )}
                                </li>
                            ))}
                        </ul>
                    </Card>
                </div>
            )}
        </>
    );
}
