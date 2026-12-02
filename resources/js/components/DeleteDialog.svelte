<script lang="ts">
    import { router } from '@inertiajs/svelte';

    import * as AlertDialog from '@/components/ui/alert-dialog';

    interface Props {
        open: boolean;
        name: string;
        action: string;
        description: string;
    }

    let { open = $bindable(), name, action, description }: Props = $props();

    let processing = $state(false);

    const destroy = () =>
        router.delete(action, {
            preserveScroll: true,
            onStart: () => (processing = true),
            onFinish: () => {
                processing = false;
                open = false;
            },
        });
</script>

<AlertDialog.Root bind:open>
    <AlertDialog.Content>
        <AlertDialog.Header>
            <AlertDialog.Title>Delete {name}?</AlertDialog.Title>
            <AlertDialog.Description>{description}</AlertDialog.Description>
        </AlertDialog.Header>
        <AlertDialog.Footer>
            <AlertDialog.Cancel disabled={processing}>Cancel</AlertDialog.Cancel>
            <AlertDialog.Action variant="destructive" disabled={processing} onclick={destroy}>Delete</AlertDialog.Action>
        </AlertDialog.Footer>
    </AlertDialog.Content>
</AlertDialog.Root>
