<script lang="ts">
    import { Form, Link } from '@inertiajs/svelte';

    import TextField from '@/components/TextField.svelte';
    import { Button } from '@/components/ui/button';
    import { Checkbox } from '@/components/ui/checkbox';
    import * as Field from '@/components/ui/field';
    import AuthLayout from '@/layouts/AuthLayout.svelte';

    interface Props {
        status: string | null;
    }

    let { status }: Props = $props();
</script>

<AuthLayout title="Log in" description="Enter your email and password to open your account.">
    {#if status}
        <p role="status" class="mb-4 text-sm text-muted-foreground">{status}</p>
    {/if}

    <Form action="/login" method="post" resetOnError={['password']}>
        {#snippet children({ errors, processing })}
            <Field.Group>
                <TextField name="email" label="Email" type="email" autocomplete="username" error={errors.email} />
                <TextField
                    name="password"
                    label="Password"
                    type="password"
                    autocomplete="current-password"
                    error={errors.password}
                />
                <Field.Field orientation="horizontal">
                    <Checkbox id="remember" name="remember" />
                    <Field.Label for="remember" class="font-normal">Remember me</Field.Label>
                </Field.Field>
                <Button type="submit" size="lg" disabled={processing}>
                    {processing ? 'Logging in...' : 'Log in'}
                </Button>
            </Field.Group>
        {/snippet}
    </Form>

    {#snippet footer()}
        No account?
        <Link href="/register" class="font-medium text-foreground underline underline-offset-4">Register</Link>
    {/snippet}
</AuthLayout>
