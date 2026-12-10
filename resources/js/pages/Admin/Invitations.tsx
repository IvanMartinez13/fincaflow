import InvitationManager from '../../components/invitation-manager';
import type { InvitationRecord, Paginated } from '../../types/administration';

export default function Invitations({ invitations }: { invitations: Paginated<InvitationRecord> }) {
    return <InvitationManager path="/admin/invitations" invitations={invitations} />;
}
