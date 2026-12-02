<script lang="ts">
  import Icon from "@iconify/svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { onMount } from "svelte";
  import { fileSelection } from "#lib/ts/page/file-selection.svelte";
  import { app } from "#lib/ts/state.svelte";
  import { dropDestination, dropMessage, dropPaths } from "#lib/ts/drop";

  let draggedPaths = $state<string[]>([]);
  let dropLabel = $state<string | null>(null);

  function folderUnderPointer(x: number, y: number): string | null {
    const element = document
      .elementFromPoint(x, y)
      ?.closest("[data-tree-path]") as HTMLElement | null;
    if (!element) return null;
    const path = element.dataset.treePath ?? "";
    return element.dataset.treeDir === "true" ? path : path.slice(0, Math.max(0, path.lastIndexOf("/")));
  }

  function showDropOverlay(paths: string[]) {
    draggedPaths = paths;
    const destination = dropDestination(paths);
    dropLabel = destination ? dropMessage(destination, paths) : null;
  }

  function hideDropOverlay() {
    draggedPaths = [];
    dropLabel = null;
    fileSelection.dropTarget = null;
  }

  onMount(() => {
    const pending = getCurrentWebview().onDragDropEvent((event) => {
      if (event.payload.type === "enter") {
        showDropOverlay(event.payload.paths);
      } else if (event.payload.type === "over") {
        if (!dropLabel && draggedPaths.length > 0) showDropOverlay(draggedPaths);
        fileSelection.dropTarget =
          app.view === "editor" && !app.target?.standalone
            ? folderUnderPointer(
                event.payload.position.x,
                event.payload.position.y,
              )
            : null;
      } else if (event.payload.type === "drop") {
        const folder = fileSelection.dropTarget;
        hideDropOverlay();
        dropPaths(event.payload.paths, folder);
      } else {
        hideDropOverlay();
      }
    });

    return () => {
      pending.then((unlisten) => unlisten());
    };
  });
</script>

{#if dropLabel}
  <div
    class="pointer-events-none fixed inset-0 z-40 flex items-center justify-center bg-[var(--backdrop)] p-8"
  >
    <div
      class="flex flex-col items-center gap-2 rounded-2xl border-2 border-dashed border-[var(--color-accent)] bg-[var(--color-surface-raised)] px-12 py-9 shadow-2xl"
    >
      <span class="mb-1 flex h-12 w-12 items-center justify-center rounded-xl bg-[var(--color-accent-soft)]">
        <Icon icon="ph:tray-arrow-down" class="text-2xl text-[var(--color-accent)]" />
      </span>
      <p class="text-sm font-medium">{dropLabel}</p>
      <p class="text-xs text-[var(--color-ink-muted)]">
        Typst files, images, and fonts are copied in.
      </p>
    </div>
  </div>
{/if}
