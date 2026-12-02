<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { BrowseEntry } from "#lib/ts/api";
  import { library } from "#lib/ts/library.svelte";

  let { entry }: { entry: BrowseEntry } = $props();

  const canStar = $derived(entry.kind === "project" || entry.kind === "document");
  const starred = $derived(library.isStarred(entry.path));

  function toggle(event: MouseEvent) {
    event.stopPropagation();
    library.toggleStar({ path: entry.path, kind: entry.kind });
  }
</script>

{#if canStar}
  <button
    class="shrink-0 rounded p-1 transition hover:bg-[var(--color-surface-sunken)] {starred
      ? 'text-amber-500'
      : 'text-[var(--color-ink-muted)] opacity-0 hover:text-amber-500 focus-visible:opacity-100 group-hover:opacity-100'}"
    aria-pressed={starred}
    aria-label={starred ? `Remove ${entry.name} from starred` : `Add ${entry.name} to starred`}
    title={starred ? "Remove from starred" : "Add to starred"}
    onclick={toggle}
    onkeydown={(event) => event.stopPropagation()}
  >
    <Icon icon={starred ? "mdi:star" : "mdi:star-outline"} class="text-base" />
  </button>
{/if}
