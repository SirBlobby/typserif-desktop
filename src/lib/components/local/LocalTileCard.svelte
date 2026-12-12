<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { Snippet } from "svelte";
  import type { BrowseEntry } from "#lib/ts/api";
  import type { ItemSelection } from "#lib/ts/local-selection.svelte";
  import SelectCheckbox from "../drive/SelectCheckbox.svelte";
  import DeviceTagChips from "./DeviceTagChips.svelte";
  import { entryIcon, formatDate, formatSize, relativeTime } from "#lib/ts/local-entries";
  import PageThumbnail from "../PageThumbnail.svelte";
  import LocalStarButton from "./LocalStarButton.svelte";
  import LocalSyncBadge from "./LocalSyncBadge.svelte";

  interface Props {
    entry: BrowseEntry;
    location: string;
    thumbnail: { kind: string; data: string } | null;
    actions: Snippet<[BrowseEntry]>;
    onactivate: (entry: BrowseEntry) => void;
    oncontextmenu: (event: MouseEvent, entry: BrowseEntry) => void;
    ondragstart: (event: DragEvent, path: string) => void;
    ondragend: () => void;
    selection: ItemSelection;
  }

  let { entry, location, thumbnail, actions, onactivate, oncontextmenu, ondragstart, ondragend, selection }: Props = $props();

  const details = $derived.by(() => {
    if (location) return location;
    if (entry.cloud_linked) {
      return entry.sync_state === "pending" ? "Not synced" : `Synced ${relativeTime(entry.last_synced_at)}`;
    }
    const size = formatSize(entry.size);
    return entry.modified ? `Edited ${formatDate(entry.modified)} · ${size}` : size;
  });
</script>

<div
  class="drive-card group flex flex-col overflow-hidden {selection.selected ? 'ring-2 ring-[var(--color-accent)]' : ''}"
  role="button"
  tabindex="0"
  draggable="true"
  onclick={(event) => {
    if (!selection.click(event)) onactivate(entry);
  }}
  onkeydown={(event) => event.key === "Enter" && onactivate(entry)}
  oncontextmenu={(event) => oncontextmenu(event, entry)}
  ondragstart={(event) => ondragstart(event, entry.path)}
  {ondragend}
>
  <div class="relative">
    <PageThumbnail
      {thumbnail}
      name={entry.name}
      fallbackIcon={entryIcon(entry)}
      fallbackClass={entry.kind === "document"
        ? "bg-[var(--color-accent-soft)] text-[var(--color-accent)]"
        : entry.kind === "drawing"
          ? "bg-orange-500/12 text-orange-500"
          : "bg-[var(--color-success)]/12 text-[var(--color-success)]"}
    />
    <SelectCheckbox {selection} label={entry.name} class="absolute right-2 top-2 z-10 bg-[var(--color-surface)] p-0.5 shadow-sm" />
  </div>

  <div class="p-4">
    <div class="flex items-center">
      <h3 class="min-w-0 flex-1 truncate pr-2 text-lg font-semibold text-[var(--color-ink)]" title={entry.name}>{entry.name}</h3>
      <LocalSyncBadge {entry} />
      <LocalStarButton {entry} />
      {@render actions(entry)}
    </div>
    <p class="mt-2 flex items-center gap-1 text-xs text-[var(--color-ink-muted)]">
      <Icon icon={location ? "mdi:folder-outline" : "mdi:clock-outline"} class="shrink-0 text-sm" />
      <span class="truncate">{details}</span>
    </p>
    <div class="mt-2"><DeviceTagChips path={entry.path} /></div>
  </div>
</div>
