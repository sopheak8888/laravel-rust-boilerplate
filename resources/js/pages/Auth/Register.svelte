<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';

    import TextField from '@/components/TextField.svelte';
    import { Button } from '@/components/ui/button';
    import * as Field from '@/components/ui/field';
    import AuthLayout from '@/layouts/AuthLayout.svelte';
</script>

<AuthLayout title="Register" description="Create an account with your name, email, and a password.">
    <Form action="/register" method="post" resetOnError={['password', 'password_confirmation']}>
        {#snippet children({ errors, processing })}
            <Field.Group>
                <TextField name="name" label="Name" autocomplete="name" error={errors.name} />
                <TextField name="email" label="Email" type="email" autocomplete="username" error={errors.email} />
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
                <Button type="submit" size="lg" disabled={processing}>
                    {processing ? 'Registering...' : 'Register'}
                </Button>
            </Field.Group>
        {/snippet}
    </Form>

    {#snippet footer()}
        Already registered?
        <Link href="/login" class="font-medium text-foreground underline underline-offset-4">Log in</Link>
    {/snippet}
</AuthLayout>
