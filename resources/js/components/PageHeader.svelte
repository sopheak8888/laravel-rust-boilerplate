<script lang="ts">
    import type { Snippet } from 'svelte';

    interface Props {
        title: string;
        description?: string;
        actions?: Snippet;
    }

    let { title, description, actions }: Props = $props();
</script>

<div class="flex flex-wrap items-end justify-between gap-4">
    <div>
        <h1 class="text-2xl font-semibold tracking-tight">{title}</h1>
        {#if description}
            <p class="mt-1 text-sm text-muted-foreground">{description}</p>
        {/if}
    </div>
    {@render actions?.()}
</div>
