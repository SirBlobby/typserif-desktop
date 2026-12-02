<script lang="ts">
  import Icon from "@iconify/svelte";
  import * as api from "#lib/ts/api";
  import { app } from "#lib/ts/state.svelte";

  interface Props {
    query: string;
    sharedOnly: boolean;
    onopen: (documentId: string, title: string) => void;
  }

  let { query, sharedOnly, onopen }: Props = $props();

  const SEARCH_DELAY_MS = 200;

  let matches = $state<api.CloudTextMatch[]>([]);
  let searching = $state(true);
  let problem = $state("");

  $effect(() => {
    const text = query;
    const shared = sharedOnly;
    void app.cloudSpace;
    let cancelled = false;
    searching = true;
    problem = "";
    const timer = setTimeout(async () => {
      try {
        const found = await api.cloudSearchText(text, shared);
        if (!cancelled) matches = found;
      } catch (error) {
        if (!cancelled) problem = api.errorMessage(error);
      } finally {
        if (!cancelled) searching = false;
      }
    }, SEARCH_DELAY_MS);
    return () => {
      cancelled = true;
      clearTimeout(timer);
    };
  });
</script>

{#if searching}
  <div class="empty-state py-16"><Icon icon="ph:circle-notch" class="animate-spin text-2xl" /></div>
{:else if problem}
  <p class="text-sm text-[var(--color-danger)]">{problem}</p>
{:else if matches.length === 0}
  <div class="empty-state py-16">
    <Icon icon="ph:magnifying-glass-minus" class="text-3xl" />
    <p class="text-sm">No cloud document contains "{query}". Type at least two characters.</p>
  </div>
{:else}
  <ul class="flex flex-col gap-3">
    {#each matches as match (match.id)}
      <li>
        <button class="card card-interactive block w-full px-5 py-4 text-left" onclick={() => onopen(match.id, match.title)}>
          <span class="flex items-center gap-2 text-[13px]">
            <Icon icon="ph:file-text" class="shrink-0 text-base text-[var(--color-accent)]" />
            <span class="truncate font-medium">{match.title}</span>
            {#if match.shared}<span class="text-[var(--color-ink-muted)]">Shared</span>{/if}
            <span class="ml-auto shrink-0 text-[11px] text-[var(--color-ink-muted)]">{match.match_count === 1 ? "1 match" : `${match.match_count} matches`}</span>
          </span>
          <span class="mt-2 block break-words font-mono text-xs text-[var(--color-ink-muted)]">{match.snippet}</span>
        </button>
      </li>
    {/each}
  </ul>
{/if}
