<script lang="ts">
  import Icon from "@iconify/svelte";
  import { parseOutline, type OutlineEntry } from "#lib/ts/editor/outline";

  interface Props {
    content: string;
    filePath: string;
    onjump: (offset: number) => void;
  }

  let { content, filePath, onjump }: Props = $props();

  const REFRESH_DELAY_MS = 200;
  const COLLAPSED_KEY = "outline-collapsed";
  const MIN_HEIGHT = 80;
  const MAX_HEIGHT = 600;

  let entries = $state.raw<OutlineEntry[]>([]);
  let collapsed = $state(localStorage.getItem(COLLAPSED_KEY) === "true");
  let panelHeight = $state(200);
  let topDepth = $derived(Math.min(...entries.map((entry) => entry.depth)));

  $effect(() => {
    const text = content;
    const path = filePath;
    const timer = setTimeout(() => (entries = parseOutline(text, path)), REFRESH_DELAY_MS);
    return () => clearTimeout(timer);
  });

  function toggle() {
    collapsed = !collapsed;
    localStorage.setItem(COLLAPSED_KEY, String(collapsed));
  }

  function startResize(event: PointerEvent) {
    event.preventDefault();
    const handle = event.currentTarget as HTMLElement;
    const startY = event.clientY;
    const startHeight = panelHeight;
    handle.setPointerCapture(event.pointerId);
    handle.onpointermove = (move) => {
      panelHeight = Math.max(MIN_HEIGHT, Math.min(MAX_HEIGHT, startHeight - (move.clientY - startY)));
    };
    handle.onpointerup = () => {
      handle.onpointermove = null;
      handle.onpointerup = null;
    };
  }
</script>

<div class="flex shrink-0 flex-col border-t border-[var(--color-line)]">
  {#if !collapsed}
    <button type="button" aria-label="Resize outline" class="h-1.5 w-full cursor-ns-resize touch-none hover:bg-[var(--color-accent-soft)]" onpointerdown={startResize}></button>
  {/if}
  <div class="flex items-center justify-between py-1 pl-3 pr-1.5">
    <span class="section-label">Outline</span>
    <button class="icon-btn icon-btn-sm" aria-label={collapsed ? "Expand outline" : "Collapse outline"} title={collapsed ? "Expand outline" : "Collapse outline"} onclick={toggle}>
      <Icon icon={collapsed ? "ph:caret-up" : "ph:caret-down"} class="text-sm" />
    </button>
  </div>
  {#if !collapsed}
    <div class="scroll-thin overflow-y-auto pb-1" style="height: {panelHeight}px">
      {#each entries as entry (entry.offset)}
        <button
          class="w-full truncate py-1 pr-2 text-left text-xs text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-muted)] hover:text-[var(--color-ink)]"
          style="padding-left: {0.75 + (entry.depth - topDepth) * 0.75}rem"
          title={entry.title}
          onclick={() => onjump(entry.offset)}
        >
          {entry.title}
        </button>
      {:else}
        <p class="px-3 py-1 text-xs text-[var(--color-ink-muted)]">No headings found.</p>
      {/each}
    </div>
  {/if}
</div>
