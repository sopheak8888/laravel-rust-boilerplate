<script lang="ts">
    import { Link } from '@inertiajs/svelte';

    import laravel from '../../images/laravel.svg';
    import Terrain from '../welcome/Terrain.svelte';

    interface Props {
        laravelVersion: string;
        authenticated: boolean;
    }

    let { laravelVersion, authenticated }: Props = $props();

    const docs = 'https://laravel.com/rust/docs';
</script>

<div
    class="relative flex min-h-screen flex-col items-center justify-center overflow-hidden bg-white text-[#706f6c]"
>
    <Terrain />

    <nav class="absolute top-6 right-6 text-sm font-medium text-[#1b1b18]">
        <Link href={authenticated ? '/dashboard' : '/login'} class="underline-offset-4 hover:underline">
            {authenticated ? 'Dashboard' : 'Log in'}
        </Link>
    </nav>

    <footer class="absolute inset-x-0 bottom-6 flex items-center justify-center gap-4">
        <img
            src={laravel}
            alt="Laravel"
            title={`Laravel for Rust v${laravelVersion}`}
            class="h-6 w-auto opacity-65"
        />
        <a
            href={docs}
            target="_blank"
            class="font-medium text-zinc-450 underline decoration-zinc-500/30 underline-offset-4 transition hover:decoration-zinc-500 text-[11px]"
        >
            Documentation
        </a>
    </footer>
</div>
