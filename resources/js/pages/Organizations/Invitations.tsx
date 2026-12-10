import InvitationManager from '../../components/invitation-manager';
import type { InvitationRecord, Paginated } from '../../types/administration';
import type { OrganizationSummary } from '../../types/organization';

export default function Invitations({
    invitations,
    organization,
    owner,
}: {
    invitations: Paginated<InvitationRecord>;
    organization: OrganizationSummary;
    owner: boolean;
}) {
    return (
        <InvitationManager
            path={'/organizations/' + encodeURIComponent(organization.slug) + '/invitations'}
            organization={organization}
            invitations={invitations}
            owner={owner}
        />
    );
}
