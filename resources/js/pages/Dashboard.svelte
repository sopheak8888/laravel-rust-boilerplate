<script module lang="ts">
    export { default as layout } from '@/layouts/AppLayout.svelte';
</script>

<script lang="ts">
    import { Link, page } from '@inertiajs/svelte';
    import ShieldIcon from '@lucide/svelte/icons/shield';

    import PageHeader from '@/components/PageHeader.svelte';
    import UserAvatar from '@/components/UserAvatar.svelte';
    import { Badge } from '@/components/ui/badge';
    import { buttonVariants } from '@/components/ui/button';
    import * as Card from '@/components/ui/card';
    import * as Empty from '@/components/ui/empty';
    import { date } from '@/lib/format';
    import type { Auth, Role, User } from '@/types';

    interface Props {
        recentUsers: User[] | null;
        roles: Role[] | null;
    }

    let { recentUsers, roles }: Props = $props();

    const auth = $derived(page.props.auth as Auth);
</script>

<PageHeader title={`Hello, ${auth.user.name}`} description={`You are logged in as ${auth.user.email}.`} />

{#if recentUsers || roles}
    <div class="grid items-start gap-6 lg:grid-cols-3">
        {#if recentUsers}
            <Card.Root class="lg:col-span-2">
                <Card.Header>
                    <Card.Title>Newest users</Card.Title>
                    <Card.Description>The last accounts that were registered.</Card.Description>
                    <Card.Action>
                        <Link href="/users" class={buttonVariants({ variant: 'outline', size: 'sm' })}>View all</Link>
                    </Card.Action>
                </Card.Header>
                <Card.Content>
                    <ul class="divide-y">
                        {#each recentUsers as user (user.id)}
                            <li class="flex items-center gap-3 py-3 first:pt-0 last:pb-0">
                                <UserAvatar name={user.name} />
                                <div class="min-w-0 flex-1">
                                    <p class="truncate font-medium">{user.name}</p>
                                    <p class="truncate text-muted-foreground">{user.email}</p>
                                </div>
                                <span class="hidden text-muted-foreground sm:block">{date(user.created_at)}</span>
                                <Badge variant={user.role ? 'secondary' : 'outline'}>{user.role?.name ?? 'No role'}</Badge>
                            </li>
                        {/each}
                    </ul>
                </Card.Content>
            </Card.Root>
        {/if}

        {#if roles}
            <Card.Root>
                <Card.Header>
                    <Card.Title>Roles</Card.Title>
                    <Card.Description>Users in each role.</Card.Description>
                    <Card.Action>
                        <Link href="/roles" class={buttonVariants({ variant: 'outline', size: 'sm' })}>Manage</Link>
                    </Card.Action>
                </Card.Header>
                <Card.Content>
                    <ul class="divide-y">
                        {#each roles as role (role.id)}
                            <li class="flex items-center justify-between gap-3 py-3 first:pt-0 last:pb-0">
                                <span class="truncate font-medium">{role.name}</span>
                                <span class="text-muted-foreground tabular-nums">{role.users_count}</span>
                            </li>
                        {/each}
                    </ul>
                </Card.Content>
            </Card.Root>
        {/if}
    </div>
{:else}
    <Empty.Root class="border">
        <Empty.Header>
            <Empty.Media variant="icon"><ShieldIcon /></Empty.Media>
            <Empty.Title>Nothing to manage yet</Empty.Title>
            <Empty.Description>Ask an administrator to give your account a role.</Empty.Description>
        </Empty.Header>
    </Empty.Root>
{/if}
