<script module lang="ts">
    export { default as layout } from '@/layouts/AppLayout.svelte';
</script>

<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';

    import PageHeader from '@/components/PageHeader.svelte';
    import RoleFields from '@/components/RoleFields.svelte';
    import { Button, buttonVariants } from '@/components/ui/button';
    import * as Card from '@/components/ui/card';
    import * as Field from '@/components/ui/field';
    import type { PermissionOption } from '@/types';

    interface Props {
        permissions: PermissionOption[];
    }

    let { permissions }: Props = $props();
</script>

<PageHeader title="Create role" description="Group permissions under one name." />

<Form action="/roles" method="post">
    {#snippet children({ errors, processing })}
        <Card.Root class="max-w-2xl">
            <Card.Content>
                <Field.Group>
                    <RoleFields {permissions} {errors} />
                </Field.Group>
            </Card.Content>
            <Card.Footer class="justify-end gap-2 border-t">
                <Link href="/roles" class={buttonVariants({ variant: 'outline' })}>Cancel</Link>
                <Button type="submit" disabled={processing}>{processing ? 'Creating...' : 'Create role'}</Button>
            </Card.Footer>
        </Card.Root>
    {/snippet}
</Form>
