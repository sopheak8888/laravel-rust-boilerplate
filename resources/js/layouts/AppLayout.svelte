<script lang="ts">
    import { Link, page, router } from '@inertiajs/svelte';
    import { onMount, type Snippet } from 'svelte';
    import { toast } from 'svelte-sonner';

    import AppSidebar from '@/components/AppSidebar.svelte';
    import * as Breadcrumb from '@/components/ui/breadcrumb';
    import { Separator } from '@/components/ui/separator';
    import * as Sidebar from '@/components/ui/sidebar';
    import { Toaster } from '@/components/ui/sonner';
    import type { Auth } from '@/types';

    let { children }: { children: Snippet } = $props();

    const trails: Record<string, { label: string; href?: string }[]> = {
        Dashboard: [{ label: 'Dashboard' }],
        'Users/Index': [{ label: 'Users' }],
        'Users/Create': [{ label: 'Users', href: '/users' }, { label: 'Register user' }],
        'Users/Edit': [{ label: 'Users', href: '/users' }, { label: 'Edit user' }],
        'Roles/Index': [{ label: 'Roles & permissions' }],
        'Roles/Create': [{ label: 'Roles & permissions', href: '/roles' }, { label: 'Create role' }],
        'Roles/Edit': [{ label: 'Roles & permissions', href: '/roles' }, { label: 'Edit role' }],
    };
    const auth = $derived(page.props.auth as Auth);
    const trail = $derived(trails[page.component] ?? []);
    const mayOpen = (href: string) => href !== '/users' || auth.permissions.includes('users.view');

    let open = $state(typeof document === 'undefined' || !document.cookie.includes('sidebar_state=false'));

    onMount(() =>
        router.on('flash', (event) => {
            const message = event.detail.flash.toast;

            if (typeof message === 'string') toast(message);
        }),
    );
</script>

<Sidebar.Provider bind:open>
    <AppSidebar />
    <Sidebar.Inset class="min-w-0">
        <header class="flex h-14 shrink-0 items-center gap-2 border-b px-4">
            <Sidebar.Trigger class="-ml-1" />
            <Separator orientation="vertical" class="mr-2 data-vertical:h-4 data-vertical:self-center" />
            <Breadcrumb.Root>
                <Breadcrumb.List>
                    {#each trail as item, index (item.label)}
                        {#if index > 0}
                            <Breadcrumb.Separator />
                        {/if}
                        <Breadcrumb.Item>
                            {#if item.href && mayOpen(item.href)}
                                <Link href={item.href} class="transition-colors hover:text-foreground">{item.label}</Link>
                            {:else}
                                <Breadcrumb.Page>{item.label}</Breadcrumb.Page>
                            {/if}
                        </Breadcrumb.Item>
                    {/each}
                </Breadcrumb.List>
            </Breadcrumb.Root>
        </header>
        <div class="mx-auto flex w-full max-w-6xl flex-1 flex-col gap-6 p-4 md:p-8">
            {@render children()}
        </div>
    </Sidebar.Inset>
</Sidebar.Provider>

<Toaster theme="light" position="top-right" />
