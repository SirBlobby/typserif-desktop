<script lang="ts">
  import Icon from "@iconify/svelte";
  import { onDestroy, untrack } from "svelte";
  import ExcalidrawCanvas from "./ExcalidrawCanvas.svelte";
  import { DrawingController } from "#lib/ts/drawing/controller.svelte";
  import { closeDrawing, type OpenDrawing } from "#lib/ts/drawing/open.svelte";
  import { app } from "#lib/ts/state.svelte";

  interface Props {
    drawing: OpenDrawing;
    template: string | null;
    embedded?: boolean;
  }

  let { drawing, template, embedded = false }: Props = $props();

  const controller = untrack(() => new DrawingController(drawing, template));
  let menuOpen = $state(false);

  async function back() {
    await controller.close();
    await closeDrawing();
  }

  function run(action: () => void) {
    menuOpen = false;
    action();
  }

  onDestroy(() => controller.close());
</script>

<svelte:window
  onclick={(event) => {
    if (!(event.target as HTMLElement).closest("[data-drawing-menu]")) menuOpen = false;
  }}
/>

<div class="flex h-full min-w-0 flex-1 flex-col">
  <div class="flex h-11 shrink-0 items-center gap-2 border-b border-[var(--color-line)] bg-[var(--color-surface)] px-3">
    {#if !embedded}
      <button class="btn btn-ghost px-2" onclick={back}>
        <Icon icon="ph:arrow-left" />
        {controller.isCloud ? "Cloud" : "Files"}
      </button>
    {/if}
    <Icon icon="mdi:draw" class="text-lg text-orange-500" />
    <span class="min-w-0 truncate text-sm font-semibold">{controller.title}</span>
    {#if controller.isCloud}
      <span class="chip bg-[var(--color-accent-soft)] text-[var(--color-accent)]"><Icon icon="ph:cloud" class="text-xs" />Cloud</span>
    {/if}
    {#if !controller.canEdit}
      <span class="chip bg-[var(--color-surface-sunken)] text-[var(--color-ink-muted)]">View only</span>
    {/if}
    {#if controller.saving}
      <Icon icon="mdi:loading" class="animate-spin text-sm text-[var(--color-ink-muted)]" />
    {/if}
    <span class="flex-1"></span>
    <span class="hidden truncate text-xs text-[var(--color-ink-muted)] md:inline">
      Use it in a document: <code class="font-mono">#image("{controller.imageName}")</code>
    </span>

    <div class="relative" data-drawing-menu>
      <button class="icon-btn" aria-label="Drawing options" aria-haspopup="menu" aria-expanded={menuOpen} onclick={() => (menuOpen = !menuOpen)}>
        <Icon icon="mdi:dots-vertical" class="text-lg" />
      </button>
      {#if menuOpen}
        <div role="menu" class="absolute right-0 top-full z-40 mt-1 w-72 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] py-1 text-sm shadow-lg">
          {#if controller.canEdit}
            <button role="menuitem" class="flex w-full items-center gap-2 px-3 py-2 text-left hover:bg-[var(--color-surface-sunken)]" onclick={() => run(() => controller.importFile())}>
              <Icon icon="mdi:file-import-outline" /> Add from .excalidraw file
            </button>
            <button role="menuitem" class="flex w-full items-center gap-2 px-3 py-2 text-left hover:bg-[var(--color-surface-sunken)]" onclick={() => run(() => controller.toggleKeepPng())}>
              <Icon icon={controller.keepPng ? "mdi:checkbox-marked" : "mdi:checkbox-blank-outline"} /> Also keep a PNG version (for LaTeX)
            </button>
          {/if}
          {#if controller.isCloud}
            <button role="menuitem" class="flex w-full items-center gap-2 px-3 py-2 text-left hover:bg-[var(--color-surface-sunken)]" onclick={() => run(() => controller.saveCopyToWorkspace())}>
              <Icon icon="mdi:download" /> Save a copy on this device
            </button>
          {:else}
            <button role="menuitem" class="flex w-full items-center gap-2 px-3 py-2 text-left hover:bg-[var(--color-surface-sunken)]" onclick={() => run(() => controller.saveNow())}>
              <Icon icon="mdi:content-save-outline" /> Save now
            </button>
          {/if}
          <p class="border-t border-[var(--color-line)] px-3 py-2 text-xs text-[var(--color-ink-muted)]">
            {controller.isCloud ? "Cloud documents" : "Documents next to it"} can use <code class="font-mono">#image("{controller.imageName}")</code>
          </p>
        </div>
      {/if}
    </div>
  </div>

  <div class="min-h-0 flex-1">
    {#await controller.library}
      <div class="empty-state h-full"><Icon icon="mdi:loading" class="animate-spin text-2xl" /></div>
    {:then library}
      <ExcalidrawCanvas
        initialScene={controller.initialScene}
        session={controller.session}
        {library}
        canEdit={controller.canEdit}
        dark={app.theme === "dark"}
        onchange={(elements) => controller.changed(elements)}
        onready={(exporter) => controller.ready(exporter)}
      />
    {/await}
  </div>
</div>
