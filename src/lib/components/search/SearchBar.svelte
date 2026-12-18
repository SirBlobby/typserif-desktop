<script lang="ts">
  import { platformKeys } from "#lib/ts/platform";
  import { untrack } from "svelte";
  import Icon from "@iconify/svelte";
  import { driveSearch } from "#lib/ts/drive-search.svelte";
  import { parseToken, searchSuggestions, type SearchScope, type SearchSuggestion } from "#lib/ts/search-filters";
  import { app } from "#lib/ts/state.svelte";

  let input = $state<HTMLInputElement | null>(null);
  let focused = $state(false);
  let highlighted = $state(-1);

  const scope = $derived<SearchScope>(app.scope === "cloud" ? "cloud" : "local");
  const suggestions = $derived(focused ? searchSuggestions(driveSearch.text, scope) : []);
  const place = $derived(scope === "cloud" ? (app.cloudFolder === "shared" ? "items shared with you" : "your whole cloud drive") : app.shortcuts.length > 0 ? "your workspace and folders" : "your workspace");

  $effect(() => {
    app.scope;
    app.currentDir;
    app.cloudFolder;
    app.cloudSpace;
    untrack(() => driveSearch.clear());
  });

  $effect(() => {
    driveSearch.text;
    highlighted = -1;
  });

  export function focus() {
    input?.focus();
    input?.select();
  }

  function choose(suggestion: SearchSuggestion) {
    if (suggestion.token) driveSearch.add(suggestion.token);
    else driveSearch.text = suggestion.label;
    input?.focus();
  }

  function commit(confirmed: boolean) {
    const token = parseToken(driveSearch.text, scope, confirmed);
    if (token) driveSearch.add(token);
    return token !== null;
  }

  function handleKey(event: KeyboardEvent) {
    const suggestion = suggestions[highlighted];
    if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      if (suggestions.length === 0) return;
      const step = event.key === "ArrowDown" ? 1 : -1;
      highlighted = highlighted === -1 && step === -1 ? suggestions.length - 1 : (highlighted + step + suggestions.length) % suggestions.length;
    } else if (event.key === "Enter") {
      event.preventDefault();
      if (suggestion) choose(suggestion);
      else commit(true);
    } else if (event.key === " " && commit(false)) {
      event.preventDefault();
    } else if (event.key === "Backspace" && driveSearch.text === "" && driveSearch.tokens.length > 0) {
      driveSearch.remove(driveSearch.tokens[driveSearch.tokens.length - 1].key);
    } else if (event.key === "Escape") {
      if (driveSearch.active) driveSearch.clear();
      else input?.blur();
    }
  }
</script>

<div class="relative w-full min-w-40 max-w-xl">
  <div
    class="flex h-9 cursor-text items-center gap-2 rounded-lg border pl-3 pr-1.5 transition-colors
      {focused ? 'border-[var(--color-accent)] bg-[var(--color-surface-raised)]' : 'border-[var(--color-line)] bg-[var(--color-surface-muted)] hover:border-[var(--color-line-strong)]'}"
    role="presentation"
    onclick={() => input?.focus()}
  >
    <Icon icon="ph:magnifying-glass" class="shrink-0 text-sm text-[var(--color-ink-muted)]" />
    {#each driveSearch.tokens as token (token.key)}
      <span class="inline-flex max-w-48 shrink-0 items-center gap-1 rounded-md border border-[var(--color-line)] bg-[var(--color-surface-sunken)] py-0.5 pl-1.5 pr-0.5 text-[11px]">
        <span class="font-semibold">{token.key}:</span>
        <span class="truncate text-[var(--color-ink-muted)]">{token.value}</span>
        <button class="rounded p-0.5 text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]" aria-label="Remove {token.key} filter" onclick={() => driveSearch.remove(token.key)}>
          <Icon icon="ph:x" class="text-[10px]" />
        </button>
      </span>
    {/each}
    <input
      bind:this={input}
      bind:value={driveSearch.text}
      placeholder={driveSearch.tokens.length === 0 ? `Search ${place}` : ""}
      aria-label="Search {place}"
      autocomplete="off"
      class="min-w-16 flex-1 select-text border-none bg-transparent p-0 text-[13px] outline-none placeholder:text-[var(--color-ink-subtle)]"
      onfocus={() => (focused = true)}
      onblur={() => (focused = false)}
      onkeydown={handleKey}
    />
    {#if driveSearch.active}
      <button class="icon-btn icon-btn-sm" aria-label="Clear search" title="Clear search" onclick={() => driveSearch.clear()}>
        <Icon icon="ph:x" class="text-xs" />
      </button>
    {:else}
      <kbd class="mr-1 shrink-0 rounded border border-[var(--color-line)] px-1.5 text-[10px] text-[var(--color-ink-subtle)]">{platformKeys("Ctrl F")}</kbd>
    {/if}
  </div>

  {#if suggestions.length > 0}
    <div class="menu scroll-thin absolute inset-x-0 top-full z-50 mt-2 max-h-[60vh] overflow-y-auto" role="listbox" aria-label="Search filters">
      <p class="section-label px-3 pb-2 pt-2">Search filters</p>
      {#each suggestions as suggestion, index (suggestion.label)}
        <button
          role="option"
          aria-selected={index === highlighted}
          tabindex="-1"
          class="menu-item gap-3 {index === highlighted ? 'bg-[var(--color-surface-sunken)]' : ''}"
          onmousedown={(event) => event.preventDefault()}
          onclick={() => choose(suggestion)}
        >
          <Icon icon={suggestion.icon} class="shrink-0 text-sm text-[var(--color-accent)]" />
          <span class="shrink-0 font-semibold">{suggestion.label}</span>
          <span class="ml-auto truncate text-[var(--color-ink-muted)]">{suggestion.description}</span>
        </button>
      {/each}
    </div>
  {/if}
</div>
