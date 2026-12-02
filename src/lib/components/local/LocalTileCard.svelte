<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { Snippet } from "svelte";
  import type { BrowseEntry } from "#lib/ts/api";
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
  }

  let { entry, location, thumbnail, actions, onactivate, oncontextmenu, ondragstart, ondragend }: Props = $props();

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
  class="drive-card group flex flex-col overflow-hidden"
  role="button"
  tabindex="0"
  draggable="true"
  onclick={() => onactivate(entry)}
  onkeydown={(event) => event.key === "Enter" && onactivate(entry)}
  oncontextmenu={(event) => oncontextmenu(event, entry)}
  ondragstart={(event) => ondragstart(event, entry.path)}
  {ondragend}
>
  <PageThumbnail
    {thumbnail}
    name={entry.name}
    fallbackIcon={entryIcon(entry)}
    fallbackClass={entry.kind === "document"
      ? "bg-[var(--color-accent-soft)] text-[var(--color-accent)]"
      : "bg-[var(--color-success)]/12 text-[var(--color-success)]"}
  />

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
  </div>
</div>
