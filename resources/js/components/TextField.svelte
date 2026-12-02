<script lang="ts">
    import type { ComponentProps } from 'svelte';

    import * as Field from '@/components/ui/field';
    import { Input } from '@/components/ui/input';

    type Props = Omit<ComponentProps<typeof Input>, 'type' | 'files'> & {
        name: string;
        label: string;
        type?: 'text' | 'email' | 'password';
        description?: string;
        error?: string;
    };

    let { name, label, type = 'text', description, error, value, ...rest }: Props = $props();
</script>

<Field.Field data-invalid={error ? true : undefined}>
    <Field.Label for={name}>{label}</Field.Label>
    <Input
        id={name}
        {name}
        {type}
        {value}
        required
        aria-invalid={error ? true : undefined}
        aria-describedby={error ? `${name}-error` : undefined}
        {...rest}
    />
    {#if description && !error}
        <Field.Description>{description}</Field.Description>
    {/if}
    {#if error}
        <Field.Error id={`${name}-error`}>{error}</Field.Error>
    {/if}
</Field.Field>
