<script lang="ts">
    import { Link, page, router } from '@inertiajs/svelte';
    import ChevronsUpDownIcon from '@lucide/svelte/icons/chevrons-up-down';
    import LayoutDashboardIcon from '@lucide/svelte/icons/layout-dashboard';
    import LogOutIcon from '@lucide/svelte/icons/log-out';
    import ShieldCheckIcon from '@lucide/svelte/icons/shield-check';
    import UsersIcon from '@lucide/svelte/icons/users';

    import UserAvatar from '@/components/UserAvatar.svelte';
    import * as DropdownMenu from '@/components/ui/dropdown-menu';
    import * as Sidebar from '@/components/ui/sidebar';
    import type { Auth } from '@/types';

    const sidebar = Sidebar.useSidebar();

    const auth = $derived(page.props.auth as Auth);
    const path = $derived(page.url.split('?')[0]);

    const groups = $derived(
        [
            {
                label: 'Overview',
                items: [{ href: '/dashboard', label: 'Dashboard', icon: LayoutDashboardIcon, permission: null }],
            },
            {
                label: 'Administration',
                items: [
                    { href: '/users', label: 'Users', icon: UsersIcon, permission: 'users.view' },
                    { href: '/roles', label: 'Roles & permissions', icon: ShieldCheckIcon, permission: 'roles.manage' },
                ],
            },
        ]
            .map((group) => ({
                ...group,
                items: group.items.filter(
                    (item) => item.permission === null || auth.permissions.includes(item.permission),
                ),
            }))
            .filter((group) => group.items.length > 0),
    );
    const current = $derived(
        groups
            .flatMap((group) => group.items)
            .filter((item) => path === item.href || path.startsWith(`${item.href}/`))
            .sort((a, b) => b.href.length - a.href.length)[0]?.href,
    );

    const closeMobile = () => sidebar.setOpenMobile(false);
</script>

<Sidebar.Root variant="inset" collapsible="icon">
    <Sidebar.Header>
        <Sidebar.Menu>
            <Sidebar.MenuItem>
                <Sidebar.MenuButton size="lg">
                    {#snippet child({ props })}
                        <Link {...props} href="/dashboard" onclick={closeMobile}>
                            <span
                                class="flex size-8 shrink-0 items-center justify-center rounded-lg bg-brand text-sm font-semibold text-white"
                                aria-hidden="true"
                            >
                                {page.props.name.charAt(0)}
                            </span>
                            <span class="truncate text-base font-semibold">{page.props.name}</span>
                        </Link>
                    {/snippet}
                </Sidebar.MenuButton>
            </Sidebar.MenuItem>
        </Sidebar.Menu>
    </Sidebar.Header>

    <Sidebar.Content>
        {#each groups as group (group.label)}
            <Sidebar.Group>
                <Sidebar.GroupLabel>{group.label}</Sidebar.GroupLabel>
                <Sidebar.GroupContent>
                    <Sidebar.Menu>
                        {#each group.items as item (item.href)}
                            <Sidebar.MenuItem>
                                <Sidebar.MenuButton isActive={current === item.href} tooltipContent={item.label}>
                                    {#snippet child({ props })}
                                        <Link
                                            {...props}
                                            href={item.href}
                                            onclick={closeMobile}
                                            aria-current={current === item.href ? 'page' : undefined}
                                        >
                                            <item.icon />
                                            <span>{item.label}</span>
                                        </Link>
                                    {/snippet}
                                </Sidebar.MenuButton>
                            </Sidebar.MenuItem>
                        {/each}
                    </Sidebar.Menu>
                </Sidebar.GroupContent>
            </Sidebar.Group>
        {/each}
    </Sidebar.Content>

    <Sidebar.Footer>
        <Sidebar.Menu>
            <Sidebar.MenuItem>
                <DropdownMenu.Root>
                    <DropdownMenu.Trigger>
                        {#snippet child({ props })}
                            <Sidebar.MenuButton {...props} size="lg" aria-label="Account menu">
                                <UserAvatar name={auth.user.name} />
                                <span class="grid flex-1 text-left leading-tight">
                                    <span class="truncate text-sm font-medium">{auth.user.name}</span>
                                    <span class="truncate text-xs text-muted-foreground">{auth.user.email}</span>
                                </span>
                                <ChevronsUpDownIcon class="ml-auto" />
                            </Sidebar.MenuButton>
                        {/snippet}
                    </DropdownMenu.Trigger>
                    <DropdownMenu.Content
                        side={sidebar.isMobile ? 'top' : 'right'}
                        align="end"
                        class="w-56 min-w-56"
                    >
                        <DropdownMenu.Label class="font-normal">
                            <span class="block truncate text-sm font-medium text-foreground">{auth.user.name}</span>
                            <span class="block truncate text-xs text-muted-foreground">{auth.user.email}</span>
                        </DropdownMenu.Label>
                        <DropdownMenu.Separator />
                        <DropdownMenu.Item onSelect={() => router.post('/logout')}>
                            <LogOutIcon />
                            Log out
                        </DropdownMenu.Item>
                    </DropdownMenu.Content>
                </DropdownMenu.Root>
            </Sidebar.MenuItem>
        </Sidebar.Menu>
    </Sidebar.Footer>
    <Sidebar.Rail />
</Sidebar.Root>
