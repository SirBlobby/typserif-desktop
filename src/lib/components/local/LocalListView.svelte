<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { Snippet } from "svelte";
  import type { BrowseEntry } from "#lib/ts/api";
  import type { ItemSelection } from "#lib/ts/local-selection.svelte";
  import { mirrorRole } from "#lib/ts/mirror";
  import SelectCheckbox from "../drive/SelectCheckbox.svelte";
  import DeviceTagChips from "./DeviceTagChips.svelte";
  import { folderIconStyle } from "#lib/ts/folder-colors";
  import { entryIcon, entryTypeLabel, formatDate, isContainer, sizeLabel } from "#lib/ts/local-entries";
  import LocalStarButton from "./LocalStarButton.svelte";
  import LocalSyncBadge from "./LocalSyncBadge.svelte";

  interface Props {
    entries: BrowseEntry[];
    dropTarget: string | null;
    actions: Snippet<[BrowseEntry]>;
    onactivate: (entry: BrowseEntry) => void;
    oncontextmenu: (event: MouseEvent, entry: BrowseEntry) => void;
    ondragstart: (event: DragEvent, path: string) => void;
    ondragend: () => void;
    ondragover: (event: DragEvent, path: string) => void;
    ondragleave: (path: string) => void;
    ondrop: (event: DragEvent, path: string) => void;
    selectionFor: (entry: BrowseEntry) => ItemSelection;
  }

  let {
    entries,
    dropTarget,
    actions,
    onactivate,
    oncontextmenu,
    ondragstart,
    ondragend,
    ondragover,
    ondragleave,
    ondrop,
    selectionFor,
  }: Props = $props();

  const columns = "grid-cols-[minmax(0,1fr)_7rem_8rem_6rem_2.5rem]";

  function iconClass(entry: BrowseEntry) {
    if (entry.kind === "project" || entry.kind === "document") return "text-[var(--color-accent)]";
    if (entry.kind === "drawing") return "text-orange-500";
    if (entry.kind === "file") return "text-[var(--color-ink-muted)]";
    return "";
  }
</script>

<div class="overflow-hidden rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)]" role="table" aria-label="Workspace items">
  <div role="row" class="grid {columns} gap-3 border-b border-[var(--color-line)] bg-[var(--color-surface-muted)] px-4 py-2 text-xs font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]">
    <span role="columnheader">Name</span>
    <span role="columnheader">Type</span>
    <span role="columnheader">Modified</span>
    <span role="columnheader">Size</span>
    <span role="columnheader" class="sr-only">Actions</span>
  </div>

  {#each entries as entry (entry.path)}
    {@const container = isContainer(entry)}
    {@const selection = selectionFor(entry)}
    <div
      role="row"
      tabindex="0"
      draggable="true"
      class="group grid {columns} cursor-pointer items-center gap-3 border-b border-[var(--color-line)] px-4 py-2 text-sm transition-colors last:border-b-0
        {dropTarget === entry.path || selection.selected ? 'bg-[var(--color-accent-soft)]' : 'hover:bg-[var(--color-surface-muted)]'}"
      onclick={(event) => {
        if (!selection.click(event)) onactivate(entry);
      }}
      onkeydown={(event) => event.key === "Enter" && onactivate(entry)}
      oncontextmenu={(event) => oncontextmenu(event, entry)}
      ondragstart={(event) => ondragstart(event, entry.path)}
      {ondragend}
      ondragover={(event) => container && ondragover(event, entry.path)}
      ondragleave={() => container && ondragleave(entry.path)}
      ondrop={(event) => container && ondrop(event, entry.path)}
    >
      <span role="cell" class="flex min-w-0 items-center gap-3">
        <SelectCheckbox {selection} label={entry.name} />
        {#if entry.kind === "folder"}
          <Icon icon={mirrorRole(entry.path) ? "mdi:folder-sync" : "mdi:folder"} class="shrink-0 text-xl" style={folderIconStyle(entry.color)} />
        {:else if entry.kind === "project"}
          <Icon icon="mdi:folder-star" class="shrink-0 text-xl text-indigo-500" />
        {:else}
          <Icon icon={entryIcon(entry)} class="shrink-0 text-xl {iconClass(entry)}" />
        {/if}
        <span class="truncate font-medium text-[var(--color-ink)]" title={entry.path}>{entry.name}</span>
        <DeviceTagChips path={entry.path} compact />
        <LocalSyncBadge {entry} />
        <LocalStarButton {entry} />
      </span>
      <span role="cell" class="truncate text-[var(--color-ink-muted)]">{entryTypeLabel(entry)}</span>
      <span role="cell" class="truncate text-[var(--color-ink-muted)]">{formatDate(entry.modified)}</span>
      <span role="cell" class="truncate tabular-nums text-[var(--color-ink-muted)]">{sizeLabel(entry)}</span>
      <span role="cell" class="flex justify-end">
        {@render actions(entry)}
      </span>
    </div>
  {/each}
</div>
