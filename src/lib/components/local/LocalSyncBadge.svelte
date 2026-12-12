<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { BrowseEntry } from "#lib/ts/api";
  import { syncLabel } from "#lib/ts/local-entries";
  import { mirrorLabels, mirrorRole } from "#lib/ts/mirror";

  let { entry }: { entry: BrowseEntry } = $props();

  const role = $derived(mirrorRole(entry.path));
</script>

{#if role}
  <span class="chip shrink-0 bg-[var(--color-accent-soft)] text-[var(--color-accent)]" title={mirrorLabels[role]}>
    <Icon icon="ph:arrows-clockwise" class="text-xs" />
    Sync
  </span>
{/if}
{#if entry.cloud_linked}
  <span class="flex shrink-0 items-center" title={syncLabel(entry)}>
    {#if entry.sync_state === "pending"}
      <Icon icon="ph:cloud-arrow-up" class="text-sm text-[var(--color-accent)]" />
    {:else}
      <Icon icon="ph:cloud-check" class="text-sm text-[var(--color-success)]" />
    {/if}
  </span>
{/if}
