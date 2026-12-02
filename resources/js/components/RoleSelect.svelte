<script lang="ts">
    import * as Field from '@/components/ui/field';
    import * as NativeSelect from '@/components/ui/native-select';
    import type { Role } from '@/types';

    interface Props {
        roles: Role[];
        value?: number | null;
        error?: string;
    }

    let { roles, value = null, error }: Props = $props();
</script>

<Field.Field data-invalid={error ? true : undefined}>
    <Field.Label for="role_id">Role</Field.Label>
    <NativeSelect.Root
        id="role_id"
        name="role_id"
        class="w-full"
        value={String(value ?? '')}
        aria-invalid={error ? true : undefined}
        aria-describedby={error ? 'role_id-error' : undefined}
    >
        <NativeSelect.Option value="">No role</NativeSelect.Option>
        {#each roles as role (role.id)}
            <NativeSelect.Option value={String(role.id)}>{role.name}</NativeSelect.Option>
        {/each}
    </NativeSelect.Root>
    {#if error}
        <Field.Error id="role_id-error">{error}</Field.Error>
    {/if}
</Field.Field>
