<script lang="ts">
    import * as Avatar from '@/components/ui/avatar';
    import { initials } from '@/lib/format';

    let { name }: { name: string } = $props();
</script>

<Avatar.Root>
    <Avatar.Fallback class="text-xs font-medium">{initials(name)}</Avatar.Fallback>
</Avatar.Root>
