<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import { fetchRecent, type RecentItem } from "#lib/ts/recent";
  import { linkedDocument, linkedProject } from "#lib/ts/state.svelte";
  import type { CloudHandlers } from "#lib/ts/cloud-entries";

  let { handlers }: { handlers: CloudHandlers } = $props();

  let items = $state<RecentItem[]>([]);

  onMount(async () => {
    items = await fetchRecent();
  });

  function open(item: RecentItem) {
    const local = item.kind === "project" ? linkedProject(item.id) : linkedDocument(item.id);
    if (local) handlers.openLocal(local.path);
    else if (item.kind === "project") handlers.cloneProject(item.id, item.name);
    else handlers.downloadDocument(item.id, item.name);
  }
</script>

{#if items.length > 0}
  <section class="mb-6">
    <h2 class="mb-2 text-xs font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]">Continue where you left off</h2>
    <div class="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3">
      {#each items as item (`${item.kind}:${item.id}`)}
        <button class="card card-interactive flex items-center gap-3 px-3 py-2 text-left" onclick={() => open(item)}>
          <Icon icon={item.kind === "project" ? "ph:folder-simple" : item.language === "latex" ? "ph:function" : "ph:file-text"} class="shrink-0 text-xl text-[var(--color-accent)]" />
          <span class="min-w-0 flex-1 truncate text-sm font-medium">{item.name}</span>
          {#if !(item.kind === "project" ? linkedProject(item.id) : linkedDocument(item.id))}
            <Icon icon="ph:cloud-arrow-down" class="shrink-0 text-sm text-[var(--color-ink-muted)]" />
          {/if}
        </button>
      {/each}
    </div>
  </section>
{/if}
