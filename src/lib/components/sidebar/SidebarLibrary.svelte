<script lang="ts">
  import SidebarItem from "./SidebarItem.svelte";
  import type { LibraryItem } from "#lib/ts/library.svelte";
  import { library } from "#lib/ts/library.svelte";
  import { app, browseTo, openTarget } from "#lib/ts/state.svelte";

  let { items, collapsed }: { items: LibraryItem[]; collapsed: boolean } = $props();

  const icons: Record<LibraryItem["kind"], string> = {
    folder: "ph:folder-simple",
    project: "ph:folder-star",
    document: "ph:file-text",
    drawing: "ph:pencil-simple-line",
    file: "ph:file",
  };

  function itemName(path: string) {
    return (path.split("/").pop() ?? path).replace(/\.(typ|tex|excalidraw)$/i, "");
  }

  async function openItem(item: LibraryItem) {
    if (item.kind === "folder") {
      app.scope = "local";
      await browseTo(item.path);
      if (app.currentDir !== item.path) library.removed(item.path);
      return;
    }
    await openTarget(item.path);
    if (app.target?.path !== item.path) library.removed(item.path);
  }
</script>

{#each items as item (item.path)}
  <SidebarItem
    label={itemName(item.path)}
    icon={icons[item.kind]}
    {collapsed}
    title={item.path}
    active={item.kind === "folder" && app.scope === "local" && app.currentDir === item.path}
    onclick={() => openItem(item)}
  />
{/each}
