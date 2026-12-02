<script lang="ts">
  import Icon from "@iconify/svelte";
  import * as api from "#lib/ts/api";
  import { app, openFile, openTarget, setError } from "#lib/ts/state.svelte";

  let { query }: { query: string } = $props();

  const SEARCH_DELAY_MS = 200;

  let matches = $state<api.TextMatch[]>([]);
  let searching = $state(true);

  $effect(() => {
    const folder = app.currentDir;
    const text = query;
    let cancelled = false;
    searching = true;
    const timer = setTimeout(async () => {
      try {
        const found = await api.searchText(folder, text);
        if (!cancelled) matches = found;
      } catch (error) {
        if (!cancelled) setError(error);
      } finally {
        if (!cancelled) searching = false;
      }
    }, SEARCH_DELAY_MS);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  });

  function parts(snippet: string) {
    const start = snippet.toLowerCase().indexOf(query);
    if (start === -1) return { before: snippet, marked: "", after: "" };
    const end = start + query.length;
    return { before: snippet.slice(0, start), marked: snippet.slice(start, end), after: snippet.slice(end) };
  }

  async function openMatch(match: api.TextMatch) {
    await openTarget(match.target);
    if (match.file && app.target?.path === match.target) await openFile(match.file);
  }
</script>

{#if searching}
  <div class="empty-state py-16"><Icon icon="ph:circle-notch" class="animate-spin text-2xl" /></div>
{:else if matches.length === 0}
  <div class="empty-state py-16">
    <Icon icon="ph:magnifying-glass-minus" class="text-3xl" />
    <p class="text-sm">No document here contains "{query}". Type at least two characters.</p>
  </div>
{:else}
  <ul class="flex flex-col gap-3">
    {#each matches as match (`${match.target}/${match.file ?? ""}`)}
      {@const snippet = parts(match.snippet)}
      <li>
        <button class="card card-interactive block w-full px-5 py-4 text-left" onclick={() => openMatch(match)}>
          <span class="flex items-center gap-2 text-[13px]">
            <Icon icon={match.file ? "ph:folder-star" : "ph:file-text"} class="shrink-0 text-base text-[var(--color-accent)]" />
            <span class="truncate font-medium">{match.target.split("/").pop()}</span>
            {#if match.file}<span class="truncate text-[var(--color-ink-muted)]">{match.file}</span>{/if}
            <span class="ml-auto shrink-0 text-[11px] text-[var(--color-ink-muted)]">{match.match_count === 1 ? "1 match" : `${match.match_count} matches`}</span>
          </span>
          <span class="mt-2 block break-words font-mono text-xs text-[var(--color-ink-muted)]">{snippet.before}<mark class="rounded bg-[var(--color-accent-soft)] px-0.5 text-[var(--color-accent)]">{snippet.marked}</mark>{snippet.after}</span>
        </button>
      </li>
    {/each}
  </ul>
{/if}
