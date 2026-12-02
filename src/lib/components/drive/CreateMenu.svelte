<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { CreateOption } from "#lib/ts/menu-actions";

  interface Props {
    options: CreateOption[];
    onnewdocument: () => void;
  }

  let { options, onnewdocument }: Props = $props();

  let open = $state(false);

  function choose(option: CreateOption) {
    open = false;
    option.run();
  }
</script>

<svelte:window
  onclick={(event) => {
    if (!(event.target as HTMLElement).closest("[data-new-menu]")) open = false;
  }}
/>

<div class="relative flex" data-new-menu>
  <button class="btn btn-primary btn-lg rounded-r-none pr-2.5 font-semibold" onclick={onnewdocument}>
    <Icon icon="mdi:file-document-plus-outline" class="text-lg" />
    New document
  </button>
  <button
    class="btn btn-primary btn-lg rounded-l-none border-l-white/25 px-2"
    aria-label="More create options"
    aria-haspopup="menu"
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    <Icon icon="mdi:chevron-down" class="text-lg" />
  </button>

  {#if open}
    <div role="menu" class="absolute right-0 top-full z-30 mt-1 w-64 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] p-1 shadow-xl">
      {#each options as option (option.label)}
        <button
          role="menuitem"
          class="flex w-full items-center gap-3 rounded-md px-3 py-2 text-left hover:bg-[var(--color-surface-sunken)]"
          onclick={() => choose(option)}
        >
          <Icon icon={option.icon} class="shrink-0 text-xl {option.color}" />
          <span>
            <span class="block text-sm font-medium text-[var(--color-ink)]">{option.label}</span>
            <span class="block text-xs text-[var(--color-ink-muted)]">{option.description}</span>
          </span>
        </button>
      {/each}
    </div>
  {/if}
</div>
