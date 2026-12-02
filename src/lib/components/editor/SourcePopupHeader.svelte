<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { SourcePopup } from "#lib/ts/preview/preview-typing.svelte";

  let { popup, onclose }: { popup: SourcePopup; onclose: () => void } = $props();

  let isError = $derived(popup.reason === "error");

  function closeOnEscape(event: KeyboardEvent) {
    if (event.key === "Escape") onclose();
  }
</script>

<svelte:window onkeydown={closeOnEscape} />

<div
  class="flex shrink-0 items-center gap-2 border-b border-[var(--color-line)] px-3 py-2 text-xs {isError
    ? 'text-[var(--color-danger)]'
    : 'text-[var(--color-ink-muted)]'}"
>
  <Icon icon={isError ? "ph:warning-circle" : "ph:code"} class="shrink-0 text-base" />
  <span class="min-w-0 flex-1 truncate" title={popup.message}>{popup.message}</span>
  <button class="icon-btn icon-btn-sm" onclick={onclose} aria-label="Close source" title="Close (Esc)">
    <Icon icon="ph:x" />
  </button>
</div>
