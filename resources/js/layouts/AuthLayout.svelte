<script lang="ts">
    import { Link, page } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';
    import { MediaQuery } from 'svelte/reactivity';

    import Terrain from '@/welcome/Terrain.svelte';

    interface Props {
        title: string;
        description: string;
        children: Snippet;
        footer: Snippet;
    }

    let { title, description, children, footer }: Props = $props();

    const wide = new MediaQuery('min-width: 1024px');
</script>

<div class="grid min-h-svh lg:grid-cols-2">
    <div class="flex flex-col p-6 md:p-10">
        <Link href="/" class="flex items-center gap-2 self-start font-semibold">
            <span
                class="flex size-8 items-center justify-center rounded-lg bg-brand text-sm text-white"
                aria-hidden="true">{page.props.name.charAt(0)}</span
            >
            {page.props.name}
        </Link>
        <main class="flex flex-1 items-center justify-center py-10">
            <div class="w-full max-w-sm">
                <h1 class="text-2xl font-semibold tracking-tight">{title}</h1>
                <p class="mt-2 text-sm text-muted-foreground">{description}</p>
                <div class="mt-8">{@render children()}</div>
                <p class="mt-6 text-sm text-muted-foreground">{@render footer()}</p>
            </div>
        </main>
    </div>
    <div class="relative hidden overflow-hidden border-l bg-sidebar lg:block" aria-hidden="true">
        {#if wide.current}
            <Terrain />
        {/if}
    </div>
</div>
