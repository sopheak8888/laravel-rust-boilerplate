<script module lang="ts">
    export { default as layout } from '@/layouts/AppLayout.svelte';
</script>

<script lang="ts">
    import { Form, Link, page } from '@inertiajs/svelte';

    import PageHeader from '@/components/PageHeader.svelte';
    import RoleSelect from '@/components/RoleSelect.svelte';
    import TextField from '@/components/TextField.svelte';
    import { Button, buttonVariants } from '@/components/ui/button';
    import * as Card from '@/components/ui/card';
    import * as Field from '@/components/ui/field';
    import type { Auth, Role, User } from '@/types';

    interface Props {
        user: User;
        roles: Role[] | null;
    }

    let { user, roles }: Props = $props();

    const auth = $derived(page.props.auth as Auth);
    const back = $derived(auth.permissions.includes('users.view') ? '/users' : '/dashboard');
</script>

<PageHeader title="Edit user" description={user.email} />

<Form action={`/users/${user.id}`} method="put">
    {#snippet children({ errors, processing })}
        <Card.Root class="max-w-2xl">
            <Card.Content>
                <Field.Group>
                    <TextField name="name" label="Name" value={user.name} error={errors.name} />
                    <TextField name="email" label="Email" type="email" value={user.email} error={errors.email} />
                    {#if roles}
                        <RoleSelect {roles} value={user.role_id} error={errors.role_id} />
                    {/if}
                </Field.Group>
            </Card.Content>
            <Card.Footer class="justify-end gap-2 border-t">
                <Link href={back} class={buttonVariants({ variant: 'outline' })}>Cancel</Link>
                <Button type="submit" disabled={processing}>{processing ? 'Saving...' : 'Save'}</Button>
            </Card.Footer>
        </Card.Root>
    {/snippet}
</Form>
