<script lang="ts">
  import Icon from "@iconify/svelte";
  import { clampMenu } from "#lib/ts/menu-position";
  import { fitOptions, MAX_ZOOM, MIN_ZOOM, zoomPercent, zoomPresets, type ZoomMode } from "#lib/ts/preview/preview-zoom";

  interface Props {
    zoom: number;
    mode: ZoomMode;
    onmode: (mode: ZoomMode) => void;
    onzoom: (zoom: number) => void;
    onstep: (direction: 1 | -1) => void;
  }

  let { zoom, mode, onmode, onzoom, onstep }: Props = $props();

  let menu = $state<{ top: number; left: number } | null>(null);

  function toggle(event: MouseEvent) {
    event.stopPropagation();
    if (menu) {
      menu = null;
      return;
    }
    const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
    menu = { top: bounds.bottom + 4, left: bounds.right - 176 };
  }

  function choose(action: () => void) {
    menu = null;
    action();
  }
</script>

<svelte:window onclick={() => (menu = null)} />

<button class="icon-btn icon-btn-sm" onclick={() => onstep(-1)} disabled={zoom <= MIN_ZOOM} aria-label="Zoom out">
  <Icon icon="ph:minus" />
</button>
<button
  class="flex w-14 items-center justify-center gap-0.5 rounded px-1 py-0.5 text-[11px] tabular-nums text-[var(--color-ink-muted)] transition-colors hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)]"
  onclick={toggle}
  aria-haspopup="menu"
  aria-expanded={menu !== null}
  title="Zoom options"
>
  {zoomPercent(zoom)}%
  <Icon icon="ph:caret-down" class="text-[9px]" />
</button>
<button class="icon-btn icon-btn-sm" onclick={() => onstep(1)} disabled={zoom >= MAX_ZOOM} aria-label="Zoom in">
  <Icon icon="ph:plus" />
</button>

{#if menu}
  <div use:clampMenu role="menu" tabindex="-1" class="menu fixed z-50 w-44" style="top: {menu.top}px; left: {menu.left}px;">
    {#each fitOptions as option (option.mode)}
      <button role="menuitem" class="menu-item" onclick={() => choose(() => onmode(option.mode))}>
        <Icon icon={option.icon} class="text-sm text-[var(--color-ink-muted)]" />
        <span class="flex-1">{option.label}</span>
        {#if mode === option.mode}<Icon icon="ph:check" class="text-sm text-[var(--color-accent)]" />{/if}
      </button>
    {/each}
    <div class="menu-separator"></div>
    {#each zoomPresets as preset (preset)}
      <button role="menuitem" class="menu-item" onclick={() => choose(() => onzoom(preset))}>
        <span class="flex-1">{zoomPercent(preset)}%</span>
        {#if mode === "manual" && Math.abs(zoom - preset) < 0.001}<Icon icon="ph:check" class="text-sm text-[var(--color-accent)]" />{/if}
      </button>
    {/each}
  </div>
{/if}
