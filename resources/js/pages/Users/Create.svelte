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
    import type { Auth, Role } from '@/types';

    interface Props {
        roles: Role[] | null;
    }

    let { roles }: Props = $props();

    const auth = $derived(page.props.auth as Auth);
    const back = $derived(auth.permissions.includes('users.view') ? '/users' : '/dashboard');
</script>

<PageHeader title="Register user" description="Create an account for another person." />

<Form action="/users" method="post" resetOnError={['password', 'password_confirmation']}>
    {#snippet children({ errors, processing })}
        <Card.Root class="max-w-2xl">
            <Card.Content>
                <Field.Group>
                    <TextField name="name" label="Name" autocomplete="off" error={errors.name} />
                    <TextField name="email" label="Email" type="email" autocomplete="off" error={errors.email} />
                    <TextField
                        name="password"
                        label="Password"
                        type="password"
                        autocomplete="new-password"
                        description="Use at least 8 characters."
                        error={errors.password}
                    />
                    <TextField
                        name="password_confirmation"
                        label="Confirm password"
                        type="password"
                        autocomplete="new-password"
                        error={errors.password_confirmation}
                    />
                    {#if roles}
                        <RoleSelect {roles} error={errors.role_id} />
                    {/if}
                </Field.Group>
            </Card.Content>
            <Card.Footer class="justify-end gap-2 border-t">
                <Link href={back} class={buttonVariants({ variant: 'outline' })}>Cancel</Link>
                <Button type="submit" disabled={processing}>{processing ? 'Registering...' : 'Register user'}</Button>
            </Card.Footer>
        </Card.Root>
    {/snippet}
</Form>
