<script lang="ts">
  import Icon from "@iconify/svelte";

  interface Props {
    tabs: string[];
    active: string | null;
    onselect: (path: string) => void;
    onclose: (path: string) => void;
  }

  let { tabs, active, onselect, onclose }: Props = $props();

  function fileName(path: string) {
    return path.split("/").pop() ?? path;
  }

  function closeOnMiddleClick(event: MouseEvent, path: string) {
    if (event.button !== 1) return;
    event.preventDefault();
    onclose(path);
  }
</script>

{#if tabs.length > 0}
  <div class="scroll-thin flex shrink-0 overflow-x-auto border-b border-[var(--color-line)] bg-[var(--color-surface-sunken)]" role="tablist" aria-label="Open files">
    {#each tabs as path (path)}
      <div
        class="group flex shrink-0 items-center border-r border-[var(--color-line)] text-xs {path === active
          ? 'bg-[var(--color-editor)] text-[var(--color-ink)]'
          : 'text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]'}"
        role="presentation"
        onauxclick={(event) => closeOnMiddleClick(event, path)}
      >
        <button role="tab" aria-selected={path === active} title={path} class="max-w-48 truncate py-1.5 pl-3 pr-1" onclick={() => onselect(path)}>
          {fileName(path)}
        </button>
        <button
          class="icon-btn icon-btn-sm mr-1 {path === active ? '' : 'opacity-0 group-hover:opacity-100 focus-visible:opacity-100'}"
          aria-label="Close {fileName(path)}"
          onclick={() => onclose(path)}
        >
          <Icon icon="ph:x" class="text-xs" />
        </button>
      </div>
    {/each}
  </div>
{/if}
