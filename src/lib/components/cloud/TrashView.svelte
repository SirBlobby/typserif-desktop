<script lang="ts">
  import { untrack } from "svelte";
  import Icon from "@iconify/svelte";
  import * as api from "#lib/ts/api";
  import type { TrashEntry, TrashListing } from "#lib/ts/api";
  import { formatShortDate } from "#lib/ts/cloud-entries";
  import { activeCloudSpace, canChangeActiveSpace } from "#lib/ts/cloud-spaces";
  import { cloudStars } from "#lib/ts/cloud-stars.svelte";
  import { app } from "#lib/ts/state.svelte";
  import { parseTimestamp } from "#lib/ts/view-filters";
  import ConfirmModal from "../ConfirmModal.svelte";
  import EmptyState from "../drive/EmptyState.svelte";

  const DAY_MS = 24 * 60 * 60 * 1000;
  const kindStyles: Record<string, { icon: string; color: string; label: string }> = {
    document: { icon: "mdi:file-document", color: "text-[var(--color-accent)]", label: "Document" },
    project: { icon: "mdi:folder-star", color: "text-indigo-500", label: "Project" },
    folder: { icon: "mdi:folder", color: "text-yellow-500", label: "Folder" },
    file: { icon: "mdi:file", color: "text-green-500", label: "File" },
  };

  let listing = $state<TrashListing | null>(null);
  let problem = $state("");
  let busy = $state(false);
  let deleting = $state<TrashEntry | null>(null);
  let confirmingEmpty = $state(false);
  let lastRequest = 0;

  const spaceName = $derived(activeCloudSpace()?.name ?? "Home");
  const canChange = $derived(canChangeActiveSpace());
  const items = $derived(listing?.items ?? []);

  $effect(() => {
    void app.cloudSpace;
    untrack(() => {
      listing = null;
      problem = "";
      deleting = null;
      confirmingEmpty = false;
      load();
    });
  });

  async function load() {
    const request = ++lastRequest;
    try {
      const loaded = await api.cloudTrash();
      if (request === lastRequest) listing = loaded;
    } catch (error) {
      if (request === lastRequest) problem = api.errorMessage(error);
    }
  }

  async function run(action: () => Promise<unknown>) {
    busy = true;
    problem = "";
    try {
      await action();
      await Promise.all([load(), cloudStars.refresh()]);
    } catch (error) {
      problem = api.errorMessage(error);
    }
    busy = false;
  }

  async function confirmDelete() {
    const entry = deleting;
    deleting = null;
    if (entry) await run(() => api.cloudDeleteTrashEntry(entry.id));
  }

  async function confirmEmpty() {
    confirmingEmpty = false;
    await run(api.cloudEmptyTrash);
  }

  function remaining(entry: TrashEntry) {
    const expires = parseTimestamp(entry.expires_at);
    if (!expires) return "";
    const days = Math.max(0, Math.ceil((expires - Date.now()) / DAY_MS));
    return days === 0 ? "Deleted for good today" : `${days} ${days === 1 ? "day" : "days"} left`;
  }
</script>

<div class="scroll-thin h-full overflow-y-auto bg-[var(--color-surface-muted)] px-6 py-6 lg:px-10">
  <header class="mb-6 flex items-end justify-between gap-3">
    <div>
      <h1 class="text-2xl font-bold text-[var(--color-ink)]">Trash</h1>
      {#if listing}
        <p class="mt-1 text-sm text-[var(--color-ink-muted)]">
          {#if listing.retention_days > 0}
            Items deleted from {spaceName} stay here for {listing.retention_days} {listing.retention_days === 1 ? "day" : "days"}, then are deleted for good.
          {:else}
            The trash is turned off on this server, so deleted items are removed straight away.
          {/if}
        </p>
      {/if}
    </div>
    {#if canChange && items.length > 0}
      <button class="btn btn-danger" disabled={busy} onclick={() => (confirmingEmpty = true)}>Empty trash</button>
    {/if}
  </header>

  {#if problem}
    <p class="mb-4 text-sm text-[var(--color-danger)]">{problem}</p>
  {/if}

  {#if listing && items.length === 0}
    <EmptyState icon="mdi:trash-can-outline" heading="The trash is empty" message="Deleted documents, projects, folders and files show up here." />
  {:else if listing}
    <ul class="divide-y divide-[var(--color-line)] overflow-hidden rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)]">
      {#each items as entry (entry.id)}
        {@const style = kindStyles[entry.kind] ?? kindStyles.file}
        <li class="flex items-center gap-4 px-4 py-3">
          <Icon icon={style.icon} class="shrink-0 text-xl {style.color}" />
          <div class="min-w-0 flex-1">
            <p class="truncate text-sm font-medium text-[var(--color-ink)]" title={entry.name}>{entry.name}</p>
            <p class="truncate text-xs text-[var(--color-ink-muted)]">
              {style.label} · From {entry.original_folder_name ?? spaceName} · Deleted {formatShortDate(entry.deleted_at)}{entry.deleted_by_name ? ` by ${entry.deleted_by_name}` : ""}
            </p>
          </div>
          <span class="text-xs tabular-nums text-[var(--color-ink-muted)]">{remaining(entry)}</span>
          {#if canChange}
            <button class="btn btn-ghost" disabled={busy} onclick={() => run(() => api.cloudRestoreTrashEntry(entry.id))}>Restore</button>
            <button class="btn btn-ghost text-[var(--color-danger)]" disabled={busy} onclick={() => (deleting = entry)}>Delete forever</button>
          {/if}
        </li>
      {/each}
    </ul>
  {:else if !problem}
    <div class="flex min-h-[45vh] items-center justify-center text-[var(--color-ink-muted)]">
      <Icon icon="ph:circle-notch" class="animate-spin text-2xl" />
    </div>
  {/if}
</div>

{#if deleting}
  <ConfirmModal
    title="Delete forever"
    message={`Delete '${deleting.name}' for good?${deleting.kind === "folder" ? " Everything inside it is deleted too." : ""} This cannot be undone.`}
    confirmLabel="Delete forever"
    onconfirm={confirmDelete}
    onclose={() => (deleting = null)}
  />
{/if}

{#if confirmingEmpty}
  <ConfirmModal
    title="Empty trash"
    message={`Delete everything in the trash of ${spaceName} for good? This cannot be undone.`}
    confirmLabel="Empty trash"
    onconfirm={confirmEmpty}
    onclose={() => (confirmingEmpty = false)}
  />
{/if}
