<script lang="ts">
  import Icon from "@iconify/svelte";
  import Modal from "../Modal.svelte";
  import * as api from "#lib/ts/api";
  import type { BrowseEntry } from "#lib/ts/api";

  interface Props {
    title: string;
    icon: string;
    confirmLabel: string;
    start: string;
    excluded?: string[];
    allowStart?: boolean;
    allowRoot?: boolean;
    onpick: (folder: string) => void;
    onclose: () => void;
  }

  let { title, icon, confirmLabel, start, excluded = [], allowStart = false, allowRoot = true, onpick, onclose }: Props = $props();

  let current = $state("");
  let folders = $state<BrowseEntry[]>([]);
  let error = $state("");

  const trail = $derived(current ? current.split("/") : []);
  const isExcluded = (path: string) => excluded.some((item) => path === item || path.startsWith(`${item}/`));

  async function open(path: string) {
    error = "";
    try {
      const entries = await api.browseWorkspace(path);
      folders = entries.filter((entry) => entry.kind === "folder" && !isExcluded(entry.path));
      current = path;
    } catch (caught) {
      if (path) await open("");
      else error = api.errorMessage(caught);
    }
  }

  $effect(() => {
    open(start);
  });
</script>

<Modal {title} {icon} {onclose}>
  <nav class="mb-2 flex flex-wrap items-center gap-1 text-xs text-[var(--color-ink-muted)]" aria-label="Folder path">
    <button class="rounded px-1.5 py-0.5 hover:text-[var(--color-ink)]" onclick={() => open("")}>Workspace</button>
    {#each trail as part, index (index)}
      <span class="opacity-50">/</span>
      <button class="rounded px-1.5 py-0.5 hover:text-[var(--color-ink)]" onclick={() => open(trail.slice(0, index + 1).join("/"))}>{part}</button>
    {/each}
  </nav>
  <div class="max-h-72 overflow-y-auto rounded-lg border border-[var(--color-line)]">
    {#each folders as folder (folder.path)}
      <button class="flex w-full items-center gap-2 border-b border-[var(--color-line)] px-3 py-2 text-left text-sm last:border-b-0 hover:bg-[var(--color-surface-sunken)]" onclick={() => open(folder.path)}>
        <Icon icon="mdi:folder" class="text-lg text-[var(--color-ink-muted)]" />
        <span class="flex-1 truncate">{folder.name}</span>
        <Icon icon="mdi:chevron-right" class="text-[var(--color-ink-muted)]" />
      </button>
    {:else}
      <p class="px-3 py-4 text-center text-xs text-[var(--color-ink-muted)]">No folders here</p>
    {/each}
  </div>
  {#if error}
    <p class="mt-2 text-xs text-[var(--color-danger)]">{error}</p>
  {/if}

  {#snippet footer()}
    <button class="btn btn-ghost" onclick={onclose}>Cancel</button>
    <button class="btn btn-primary" disabled={(!allowStart && current === start) || (!allowRoot && current === "")} onclick={() => onpick(current)}>{confirmLabel}</button>
  {/snippet}
</Modal>
