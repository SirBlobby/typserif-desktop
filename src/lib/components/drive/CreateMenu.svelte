<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { CreateOption } from "#lib/ts/menu-actions";

  interface Props {
    createItems: CreateOption[];
    importItems: CreateOption[];
  }

  let { createItems, importItems }: Props = $props();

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
  onkeydown={(event) => {
    if (event.key === "Escape") open = false;
  }}
/>

<div class="relative" data-new-menu>
  <button
    class="btn btn-primary btn-lg font-semibold"
    aria-haspopup="menu"
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    <Icon icon="mdi:plus" class="text-lg" />
    New
    <Icon icon={open ? "mdi:chevron-up" : "mdi:chevron-down"} class="text-lg" />
  </button>

  {#if open}
    <div role="menu" aria-label="Create new" class="absolute right-0 top-full z-30 mt-1 w-[21rem] rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] p-2 shadow-xl">
      <p class="px-1.5 pb-1.5 text-[11px] font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Create</p>
      <div class="grid grid-cols-3 gap-1">
        {#each createItems as option (option.label)}
          <button
            role="menuitem"
            title={option.description}
            class="flex flex-col items-center gap-1.5 rounded-md px-1 py-2.5 text-center hover:bg-[var(--color-surface-sunken)] focus-visible:bg-[var(--color-surface-sunken)] focus-visible:outline-none"
            onclick={() => choose(option)}
          >
            <span class="flex h-9 w-9 items-center justify-center rounded-md bg-[var(--color-surface-muted)]">
              <Icon icon={option.icon} class="text-xl {option.color}" />
            </span>
            <span class="text-xs font-medium leading-tight text-[var(--color-ink)]">{option.label}</span>
          </button>
        {/each}
      </div>

      {#if importItems.length > 0}
        <div class="mt-2 border-t border-[var(--color-line)] pt-2">
          <p class="px-1.5 pb-1 text-[11px] font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Import</p>
          <div class="flex flex-col">
            {#each importItems as option (option.label)}
              <button
                role="menuitem"
                class="flex items-center gap-2.5 rounded-md px-1.5 py-1.5 text-left hover:bg-[var(--color-surface-sunken)] focus-visible:bg-[var(--color-surface-sunken)] focus-visible:outline-none"
                onclick={() => choose(option)}
              >
                <Icon icon={option.icon} class="shrink-0 text-lg {option.color}" />
                <span class="text-sm text-[var(--color-ink)]">{option.label}</span>
                <span class="ml-auto truncate text-xs text-[var(--color-ink-muted)]">{option.description}</span>
              </button>
            {/each}
          </div>
        </div>
      {/if}
    </div>
  {/if}
</div>
