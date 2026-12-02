<script module lang="ts">
    export { default as layout } from '@/layouts/AppLayout.svelte';
</script>

<script lang="ts">
    import { Link, page, router } from '@inertiajs/svelte';
    import EllipsisIcon from '@lucide/svelte/icons/ellipsis';
    import PencilIcon from '@lucide/svelte/icons/pencil';
    import TrashIcon from '@lucide/svelte/icons/trash-2';
    import UserPlusIcon from '@lucide/svelte/icons/user-plus';

    import DeleteDialog from '@/components/DeleteDialog.svelte';
    import PageHeader from '@/components/PageHeader.svelte';
    import UserAvatar from '@/components/UserAvatar.svelte';
    import { Badge } from '@/components/ui/badge';
    import { Button, buttonVariants } from '@/components/ui/button';
    import * as Card from '@/components/ui/card';
    import * as DropdownMenu from '@/components/ui/dropdown-menu';
    import * as Table from '@/components/ui/table';
    import { date } from '@/lib/format';
    import type { Auth, Paginated, User } from '@/types';

    interface Props {
        users: Paginated<User>;
    }

    let { users }: Props = $props();

    let deleting = $state<User | null>(null);
    let confirming = $state(false);

    const auth = $derived(page.props.auth as Auth);

    const can = (permission: string) => auth.permissions.includes(permission);
    const mayChange = (user: User, permission: string) =>
        can(permission) && (can('roles.manage') || !user.role?.permissions.includes('roles.manage'));
    const mayDelete = (user: User) => user.id !== auth.user.id && mayChange(user, 'users.delete');
</script>

<PageHeader title="Users" description={`${users.total} ${users.total === 1 ? 'account' : 'accounts'}`}>
    {#snippet actions()}
        {#if can('users.create')}
            <Link href="/users/create" class={buttonVariants()}><UserPlusIcon />Register user</Link>
        {/if}
    {/snippet}
</PageHeader>

<Card.Root class="py-0">
    <Table.Root>
        <Table.Header>
            <Table.Row>
                <Table.Head class="pl-4">User</Table.Head>
                <Table.Head>Role</Table.Head>
                <Table.Head class="hidden sm:table-cell">Joined</Table.Head>
                <Table.Head class="w-12 pr-4"><span class="sr-only">Actions</span></Table.Head>
            </Table.Row>
        </Table.Header>
        <Table.Body>
            {#each users.data as user (user.id)}
                <Table.Row>
                    <Table.Cell class="py-3 pl-4">
                        <div class="flex items-center gap-3">
                            <UserAvatar name={user.name} />
                            <div class="min-w-0">
                                <p class="truncate font-medium">{user.name}</p>
                                <p class="max-w-28 truncate text-muted-foreground sm:max-w-none">{user.email}</p>
                            </div>
                        </div>
                    </Table.Cell>
                    <Table.Cell>
                        <Badge variant={user.role ? 'secondary' : 'outline'}>{user.role?.name ?? 'No role'}</Badge>
                    </Table.Cell>
                    <Table.Cell class="hidden text-muted-foreground sm:table-cell">{date(user.created_at)}</Table.Cell>
                    <Table.Cell class="pr-4 text-right">
                        {#if mayChange(user, 'users.update') || mayDelete(user)}
                            <DropdownMenu.Root>
                                <DropdownMenu.Trigger>
                                    {#snippet child({ props })}
                                        <Button
                                            {...props}
                                            variant="ghost"
                                            size="icon-sm"
                                            aria-label={`Actions for ${user.name}`}
                                        >
                                            <EllipsisIcon />
                                        </Button>
                                    {/snippet}
                                </DropdownMenu.Trigger>
                                <DropdownMenu.Content align="end">
                                    {#if mayChange(user, 'users.update')}
                                        <DropdownMenu.Item onSelect={() => router.visit(`/users/${user.id}/edit`)}>
                                            <PencilIcon />
                                            Edit
                                        </DropdownMenu.Item>
                                    {/if}
                                    {#if mayDelete(user)}
                                        <DropdownMenu.Item
                                            variant="destructive"
                                            onSelect={() => {
                                                deleting = user;
                                                confirming = true;
                                            }}
                                        >
                                            <TrashIcon />
                                            Delete
                                        </DropdownMenu.Item>
                                    {/if}
                                </DropdownMenu.Content>
                            </DropdownMenu.Root>
                        {/if}
                    </Table.Cell>
                </Table.Row>
            {/each}
        </Table.Body>
    </Table.Root>
</Card.Root>

{#if users.last_page > 1}
    <nav aria-label="Pages" class="flex items-center justify-between gap-4 text-sm text-muted-foreground">
        <span>Page {users.current_page} of {users.last_page}</span>
        <div class="flex gap-2">
            {#if users.prev_page_url}
                <Link href={users.prev_page_url} class={buttonVariants({ variant: 'outline', size: 'sm' })}>Previous</Link>
            {/if}
            {#if users.next_page_url}
                <Link href={users.next_page_url} class={buttonVariants({ variant: 'outline', size: 'sm' })}>Next</Link>
            {/if}
        </div>
    </nav>
{/if}

<DeleteDialog
    bind:open={confirming}
    name={deleting?.name ?? ''}
    action={`/users/${deleting?.id}`}
    description="The account is removed permanently. The user can no longer log in."
/>
