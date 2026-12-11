import { Form } from '@inertiajs/react';
import { IconArrowRight, IconBuilding, IconCheck } from '@tabler/icons-react';
import { Alert, Badge, Button, Card, EmptyState, PageHeader } from '../../components/ui/primitives';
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
                <Card className="max-w-3xl">
                    <ul className="divide-y divide-line">
                        {organizations.map(({ slug, name, role }) => (
                            <li key={slug} className="px-4 py-4 sm:px-5">
                                <Form action="/active-organization" method="post">
                                    {({ errors, processing }) => (
                                        <div className="grid gap-3">
                                            <input type="hidden" name="slug" value={slug} />
                                            <div className="flex flex-wrap items-center gap-3">
                                                <span className="grid size-10 shrink-0 place-items-center rounded-lg bg-primary-soft text-secondary">
                                                    <IconBuilding className="size-5" aria-hidden />
                                                </span>
                                                <div className="min-w-0 grow basis-36">
                                                    <p className="font-semibold wrap-anywhere">{name}</p>
                                                    <p className="text-sm text-muted">{roleLabels[role]}</p>
                                                </div>
                                                {activeSlug === slug && (
                                                    <Badge tone="success">
                                                        <IconCheck aria-hidden className="size-3.5" /> Activa
                                                    </Badge>
                                                )}
                                                <Button
                                                    type="submit"
                                                    variant={activeSlug === slug ? 'outline' : 'primary'}
                                                    busy={processing}
                                                    aria-label={`Abrir ${name}`}
                                                >
                                                    Abrir <IconArrowRight aria-hidden className="size-4" />
                                                </Button>
                                            </div>
                                            {errors.slug && <Alert tone="danger">{errors.slug}</Alert>}
                                        </div>
                                    )}
                                </Form>
                            </li>
                        ))}
                    </ul>
                </Card>
            )}
        </>
    );
}
