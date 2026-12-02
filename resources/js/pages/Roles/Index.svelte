<script module lang="ts">
    export { default as layout } from '@/layouts/AppLayout.svelte';
</script>

<script lang="ts">
    import { Link, router } from '@inertiajs/svelte';
    import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
    import PencilIcon from '@lucide/svelte/icons/pencil';
    import PlusIcon from '@lucide/svelte/icons/plus';
    import TrashIcon from '@lucide/svelte/icons/trash-2';

    import DeleteDialog from '@/components/DeleteDialog.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import { Badge } from '@/components/ui/badge';
    import { Button, buttonVariants } from '@/components/ui/button';
    import * as Card from '@/components/ui/card';
    import * as DropdownMenu from '@/components/ui/dropdown-menu';
    import * as Table from '@/components/ui/table';
    import type { PermissionOption, Role } from '@/types';

    interface Props {
        roles: Role[];
        permissions: PermissionOption[];
    }

    let { roles, permissions }: Props = $props();

    let deleting = $state<Role | null>(null);
    let confirming = $state(false);

    const granted = (role: Role) => permissions.filter((permission) => role.permissions.includes(permission.value));
</script>

<PageHeader title="Roles & permissions" description="Each role grants its users a set of permissions.">
    {#snippet actions()}
        <Link href="/roles/create" class={buttonVariants()}><PlusIcon />Create role</Link>
    {/snippet}
</PageHeader>

<Card.Root class="py-0">
    <Table.Root>
        <Table.Header>
            <Table.Row>
                <Table.Head class="pl-4">Role</Table.Head>
                <Table.Head>Permissions</Table.Head>
                <Table.Head class="text-right">Users</Table.Head>
                <Table.Head class="w-12 pr-4"><span class="sr-only">Actions</span></Table.Head>
            </Table.Row>
        </Table.Header>
        <Table.Body>
            {#each roles as role (role.id)}
                <Table.Row>
                    <Table.Cell class="py-3 pl-4 font-medium">{role.name}</Table.Cell>
                    <Table.Cell class="whitespace-normal">
                        <div class="flex min-w-40 flex-wrap gap-1.5">
                            {#each granted(role) as permission (permission.value)}
                                <Badge variant="secondary">{permission.label}</Badge>
                            {:else}
                                <span class="text-muted-foreground">None</span>
                            {/each}
                        </div>
                    </Table.Cell>
                    <Table.Cell class="text-right tabular-nums">{role.users_count}</Table.Cell>
                    <Table.Cell class="pr-4 text-right">
                        <DropdownMenu.Root>
                            <DropdownMenu.Trigger>
                                {#snippet child({ props })}
                                    <Button
                                        {...props}
                                        variant="ghost"
                                        size="icon-sm"
                                        aria-label={`Actions for ${role.name}`}
                                    >
                                        <EllipsisIcon />
                                    </Button>
                                {/snippet}
                            </DropdownMenu.Trigger>
                            <DropdownMenu.Content align="end">
                                <DropdownMenu.Item onSelect={() => router.visit(`/roles/${role.id}/edit`)}>
                                    <PencilIcon />
                                    Edit
                                </DropdownMenu.Item>
                                <DropdownMenu.Item
                                    variant="destructive"
                                    disabled={role.users_count !== 0}
                                    onSelect={() => {
                                        deleting = role;
                                        confirming = true;
                                    }}
                                >
                                    <TrashIcon />
                                    Delete
                                </DropdownMenu.Item>
                            </DropdownMenu.Content>
                        </DropdownMenu.Root>
                    </Table.Cell>
                </Table.Row>
            {:else}
                <Table.Row>
                    <Table.Cell colspan={4} class="py-8 text-center text-muted-foreground">
                        No roles yet. Create a role to give users permissions.
                    </Table.Cell>
                </Table.Row>
            {/each}
        </Table.Body>
    </Table.Root>
</Card.Root>

<DeleteDialog
    bind:open={confirming}
    name={deleting?.name ?? ''}
    action={`/roles/${deleting?.id}`}
    description="The role is removed permanently. No user has this role."
/>
