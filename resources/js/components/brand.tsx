import { IconBuildingCommunity } from '@tabler/icons-react';

export default function Brand({ compact = false }: { compact?: boolean }) {
    return (
        <span className="inline-flex items-center gap-3 text-lg font-semibold tracking-tight text-surface">
            <span className="grid size-9 shrink-0 place-items-center rounded-lg bg-secondary text-surface">
                <IconBuildingCommunity aria-hidden className="size-5" stroke={1.7} />
            </span>
            <span className={compact ? 'sr-only' : undefined}>FincaFlow</span>
        </span>
    );
}
