<script lang="ts">
  import * as api from "#lib/ts/api";
  import type { FileMatch } from "#lib/ts/api";
  import PaletteShell from "./PaletteShell.svelte";

  interface Props {
    targetPath: string;
    onreveal: (match: FileMatch) => void;
    onclose: () => void;
  }

  let { targetPath, onreveal, onclose }: Props = $props();

  const SEARCH_DELAY_MS = 150;

  let query = $state("");
  let selectedIndex = $state(0);
  let matches = $state.raw<FileMatch[]>([]);
  let searchError = $state("");
  let fileCount = $derived(new Set(matches.map((match) => match.file)).size);

  $effect(() => {
    const search = query.trim();
    let cancelled = false;
    const timer = setTimeout(async () => {
      try {
        const found = await api.findInFiles(targetPath, search);
        if (cancelled) return;
        matches = found;
        searchError = "";
      } catch (error) {
        if (cancelled) return;
        matches = [];
        searchError = api.errorMessage(error);
      }
      selectedIndex = 0;
    }, SEARCH_DELAY_MS);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  });

  function choose(index: number) {
    const match = matches[index];
    if (!match) return;
    onclose();
    onreveal(match);
  }
</script>

<PaletteShell
  label="Find in Files"
  icon="ph:file-magnifying-glass"
  placeholder="Find in files"
  bind:query
  bind:selectedIndex
  resultCount={matches.length}
  hint={`${matches.length} results in ${fileCount} files`}
  onchoose={choose}
  {onclose}
>
  {#each matches as match, index (match.file + ":" + match.offset)}
    {#if index === 0 || matches[index - 1].file !== match.file}
      <p class="truncate px-3 pb-0.5 pt-2 text-xs font-semibold" title={match.file}>{match.file}</p>
    {/if}
    <button
      role="option"
      aria-selected={index === selectedIndex}
      onmousemove={() => (selectedIndex = index)}
      onclick={() => choose(index)}
      class="flex w-full min-w-0 items-baseline gap-2 px-3 py-1 text-left font-mono text-xs {index === selectedIndex ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : ''}"
    >
      <span class="w-8 shrink-0 text-right tabular-nums text-[var(--color-ink-muted)]">{match.line_number}</span>
      <span class="truncate">{match.line}</span>
    </button>
  {:else}
    <p class="px-3 py-3 text-center text-sm text-[var(--color-ink-muted)]">
      {searchError || (query.trim().length < 2 ? "Type at least 2 characters to search." : "No results.")}
    </p>
  {/each}
</PaletteShell>
