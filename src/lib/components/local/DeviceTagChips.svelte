<script lang="ts">
  import { deviceTagsByPath } from "#lib/ts/device-tags";

  let { path, compact = false }: { path: string; compact?: boolean } = $props();

  const tags = $derived($deviceTagsByPath.get(path) ?? []);
</script>

{#if tags.length > 0}
  <span class="pointer-events-none flex min-w-0 flex-wrap items-center gap-1">
    {#each tags as tag (tag.id)}
      <span
        class="inline-flex max-w-[8rem] items-center gap-1 truncate rounded-full border px-1.5 {compact ? 'py-0 text-[10px]' : 'py-0.5 text-[11px]'} font-medium"
        style="border-color: {tag.color}; color: {tag.color}; background: color-mix(in srgb, {tag.color} 12%, transparent);"
        title={tag.name}
      >
        {tag.name}
      </span>
    {/each}
  </span>
{/if}
