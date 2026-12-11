import { useState } from 'react';
import * as AlertDialog from '@radix-ui/react-alert-dialog';
import * as Dropdown from '@radix-ui/react-dropdown-menu';
import * as Dialog from '@radix-ui/react-dialog';
import { IconX } from '@tabler/icons-react';
import type { ComponentProps, ReactNode } from 'react';

export function DropdownMenu({
    trigger,
    children,
    side = 'bottom',
    align = 'end',
}: {
    trigger: ReactNode;
    children: ReactNode;
    side?: ComponentProps<typeof Dropdown.Content>['side'];
    align?: ComponentProps<typeof Dropdown.Content>['align'];
}) {
    return (
        <Dropdown.Root>
            <Dropdown.Trigger asChild>{trigger}</Dropdown.Trigger>
            <Dropdown.Portal>
                <Dropdown.Content
                    side={side}
                    align={align}
                    sideOffset={8}
                    collisionPadding={12}
                    className="ui-menu z-50 max-w-[calc(100vw-1.5rem)] max-h-(--radix-dropdown-menu-content-available-height) min-w-52 overflow-auto rounded-xl border border-line bg-surface p-1.5 text-ink shadow-lg"
                >
                    {children}
                </Dropdown.Content>
            </Dropdown.Portal>
        </Dropdown.Root>
    );
}

export function MenuItem({ className = '', ...props }: ComponentProps<typeof Dropdown.Item>) {
    return (
        <Dropdown.Item
            {...props}
            className={
                'flex min-h-10 w-full cursor-pointer items-center gap-2.5 rounded-md px-2.5 py-2 text-left text-sm outline-none data-highlighted:bg-primary-soft data-highlighted:text-secondary ' +
                className
            }
        />
    );
}

export const MenuSeparator = () => <Dropdown.Separator className="my-1 border-t border-line" />;

export function Sheet({
    open,
    onOpenChange,
    trigger,
    children,
}: {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    trigger: ReactNode;
    children: ReactNode;
}) {
    return (
        <Dialog.Root open={open} onOpenChange={onOpenChange}>
            <Dialog.Trigger asChild>{trigger}</Dialog.Trigger>
            <Dialog.Portal>
                <Dialog.Overlay className="fixed inset-0 z-40 bg-sidebar/55 backdrop-blur-[2px] lg:hidden" />
                <Dialog.Content className="fixed inset-y-0 left-0 z-50 w-72 max-w-[88vw] bg-sidebar outline-none lg:hidden">
                    <Dialog.Title className="sr-only">Navegación principal</Dialog.Title>
                    <Dialog.Description className="sr-only">Selecciona una sección de FincaFlow.</Dialog.Description>
                    <Dialog.Close
                        aria-label="Cerrar menú"
                        className="absolute top-3 right-3 z-10 grid size-10 cursor-pointer place-items-center rounded-lg text-sidebar-ink hover:bg-sidebar-raised"
                    >
                        <IconX aria-hidden className="size-5" />
                    </Dialog.Close>
                    {children}
                </Dialog.Content>
            </Dialog.Portal>
        </Dialog.Root>
    );
}

export function ConfirmDialog({
    trigger,
    title,
    description,
    children,
}: {
    trigger: ReactNode;
    title: string;
    description: string;
    children: (close: () => void) => ReactNode;
}) {
    const [open, setOpen] = useState(false);
    return (
        <AlertDialog.Root open={open} onOpenChange={setOpen}>
            <AlertDialog.Trigger asChild>{trigger}</AlertDialog.Trigger>
            <AlertDialog.Portal>
                <AlertDialog.Overlay className="fixed inset-0 z-40 bg-sidebar/55 backdrop-blur-[2px]" />
                <AlertDialog.Content className="ui-dialog fixed top-1/2 left-1/2 z-50 grid max-h-[calc(100dvh-2rem)] overflow-y-auto w-[calc(100%-2rem)] max-w-md -translate-1/2 gap-3 rounded-xl border border-line bg-surface p-6 shadow-lg">
                    <AlertDialog.Title className="text-lg font-semibold">{title}</AlertDialog.Title>
                    <AlertDialog.Description className="text-sm leading-6 wrap-break-word text-muted">
                        {description}
                    </AlertDialog.Description>
                    {children(() => setOpen(false))}
                </AlertDialog.Content>
            </AlertDialog.Portal>
        </AlertDialog.Root>
    );
}

export const ConfirmCancel = AlertDialog.Cancel;
