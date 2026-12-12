<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { Snippet } from "svelte";
  import type { BrowseEntry } from "#lib/ts/api";
  import type { ItemSelection } from "#lib/ts/local-selection.svelte";
  import { mirrorRole } from "#lib/ts/mirror";
  import SelectCheckbox from "../drive/SelectCheckbox.svelte";
  import DeviceTagChips from "./DeviceTagChips.svelte";
  import { folderIconStyle, folderTileStyle } from "#lib/ts/folder-colors";
  import LocalStarButton from "./LocalStarButton.svelte";
  import LocalSyncBadge from "./LocalSyncBadge.svelte";

  interface Props {
    entry: BrowseEntry;
    location: string;
    dropActive: boolean;
    actions: Snippet<[BrowseEntry]>;
    onactivate: (entry: BrowseEntry) => void;
    oncontextmenu: (event: MouseEvent, entry: BrowseEntry) => void;
    ondragstart: (event: DragEvent, path: string) => void;
    ondragend: () => void;
    selection: ItemSelection;
    ondragover: (event: DragEvent, path: string) => void;
    ondragleave: (path: string) => void;
    ondrop: (event: DragEvent, path: string) => void;
  }

  let {
    entry,
    location,
    dropActive,
    actions,
    onactivate,
    oncontextmenu,
    ondragstart,
    ondragend,
    ondragover,
    ondragleave,
    ondrop,
    selection,
  }: Props = $props();

  const isProject = $derived(entry.kind === "project");
  const itemCount = $derived(entry.child_count === 1 ? "1 item" : `${entry.child_count} items`);
  const details = $derived([location, isProject ? "Project" : "", itemCount].filter(Boolean).join(" · "));
</script>

<div
  class="drive-card group flex items-center p-3 {dropActive ? 'drive-card-target' : ''} {selection.selected ? 'ring-2 ring-[var(--color-accent)]' : ''}"
  role="button"
  tabindex="0"
  title={entry.name}
  draggable="true"
  onclick={(event) => {
    if (!selection.click(event)) onactivate(entry);
  }}
  onkeydown={(event) => event.key === "Enter" && onactivate(entry)}
  oncontextmenu={(event) => oncontextmenu(event, entry)}
  ondragstart={(event) => ondragstart(event, entry.path)}
  {ondragend}
  ondragover={(event) => ondragover(event, entry.path)}
  ondragleave={() => ondragleave(entry.path)}
  ondrop={(event) => ondrop(event, entry.path)}
>
  <SelectCheckbox {selection} label={entry.name} class="mr-2" />
  <div
    class="mr-3 flex h-10 w-10 shrink-0 items-center justify-center rounded-md transition-transform group-hover:scale-105
      {isProject ? 'bg-indigo-500/10' : ''}"
    style={isProject ? undefined : folderTileStyle(entry.color)}
  >
    <Icon
      icon={isProject ? "mdi:folder-star" : mirrorRole(entry.path) ? "mdi:folder-sync" : "mdi:folder"}
      class="text-2xl {isProject ? 'text-indigo-500' : ''}"
      style={isProject ? undefined : folderIconStyle(entry.color)}
    />
  </div>
  <div class="min-w-0 flex-1">
    <div class="flex items-center gap-1.5">
      <p class="truncate text-sm font-medium text-[var(--color-ink)]">{entry.name}</p>
      <LocalSyncBadge {entry} />
    </div>
    <p class="truncate text-xs text-[var(--color-ink-muted)]">{details}</p>
    <DeviceTagChips path={entry.path} compact />
  </div>
  <LocalStarButton {entry} />
  {@render actions(entry)}
</div>
