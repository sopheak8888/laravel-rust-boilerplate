<script lang="ts">
    import TextField from '@/components/TextField.svelte';
    import { Checkbox } from '@/components/ui/checkbox';
    import * as Field from '@/components/ui/field';
    import type { PermissionOption, Role } from '@/types';

    interface Props {
        role?: Role;
        permissions: PermissionOption[];
        errors: Record<string, string>;
    }

    let { role, permissions, errors }: Props = $props();
</script>

<TextField name="name" label="Name" value={role?.name ?? ''} error={errors.name} />

<Field.Set>
    <Field.Legend variant="label">Permissions</Field.Legend>
    <Field.Description>Users with this role can do the selected actions.</Field.Description>
    <div class="grid gap-3">
        {#each permissions as permission (permission.value)}
            <Field.Field orientation="horizontal">
                <Checkbox
                    id={permission.value}
                    name="permissions[]"
                    value={permission.value}
                    checked={role?.permissions.includes(permission.value) ?? false}
                />
                <Field.Label for={permission.value} class="font-normal">{permission.label}</Field.Label>
            </Field.Field>
        {/each}
    </div>
    {#if errors.permissions}
        <Field.Error>{errors.permissions}</Field.Error>
    {/if}
</Field.Set>
