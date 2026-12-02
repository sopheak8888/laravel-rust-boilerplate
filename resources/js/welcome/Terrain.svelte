<!-- Draws the WebGPU terrain, keeping the sky image for browsers without WebGPU. -->
<script lang="ts">
    import { onMount } from 'svelte';

    import sky from '../../images/sky.webp';

    let canvas: HTMLCanvasElement;
    let rendering = $state(false);

    onMount(() => {
        let stop: (() => void) | undefined;
        let cancelled = false;

        import('./terrain')
            .then(({ renderTerrain }) => renderTerrain(canvas))
            .then((dispose) => {
                if (cancelled) return dispose();
                stop = dispose;
                rendering = true;
            })
            .catch(() => undefined);

        return () => {
            cancelled = true;
            stop?.();
        };
    });
</script>

{#if !rendering}
    <div
        class="absolute inset-0 bg-cover bg-top bg-no-repeat opacity-20"
        style:background-image={`url(${sky})`}
    ></div>
{/if}
<canvas bind:this={canvas} aria-hidden="true" class="pointer-events-none absolute inset-0 size-full"></canvas>
