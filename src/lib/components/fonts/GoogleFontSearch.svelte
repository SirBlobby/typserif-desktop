<script lang="ts">
  import Icon from "@iconify/svelte";
  import { setError } from "#lib/ts/state.svelte";
  import type { GoogleFamily } from "#lib/ts/fonts-library";

  interface Props {
    actionLabel: string;
    search: (query: string) => Promise<GoogleFamily[]>;
    add: (family: GoogleFamily) => Promise<void>;
  }

  let { actionLabel, search, add }: Props = $props();

  let query = $state("");
  let results = $state<GoogleFamily[]>([]);
  let busy = $state<string | null>(null);
  let searched = $state(false);

  async function act(id: string, action: () => Promise<void>) {
    busy = id;
    try {
      await action();
    } catch (error) {
      setError(error);
    }
    busy = null;
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!query.trim()) return;
    act("search", async () => {
      results = await search(query.trim());
      searched = true;
    });
  }
</script>

<form class="flex gap-2" onsubmit={submit}>
  <input class="field flex-1" placeholder="Search Google Fonts" aria-label="Search Google Fonts" bind:value={query} />
  <button type="submit" class="btn btn-secondary" disabled={busy !== null}>
    <Icon icon={busy === "search" ? "mdi:loading" : "mdi:magnify"} class={busy === "search" ? "animate-spin" : ""} /> Search
  </button>
</form>
{#if results.length > 0}
  <ul class="mt-2 divide-y divide-[var(--color-line)] rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)]">
    {#each results as result (result.family)}
      <li class="flex items-center gap-3 px-3 py-2">
        <div class="min-w-0 flex-1">
          <p class="truncate text-sm">{result.family}</p>
          <p class="text-xs text-[var(--color-ink-muted)]">{result.category} · {result.styles.length} styles</p>
        </div>
        <button class="btn btn-ghost" disabled={busy !== null} onclick={() => act(result.family, () => add(result))}>
          <Icon icon={busy === result.family ? "mdi:loading" : "mdi:plus"} class={busy === result.family ? "animate-spin" : ""} />
          {actionLabel}
        </button>
      </li>
    {/each}
  </ul>
{:else if searched}
  <p class="mt-2 text-xs text-[var(--color-ink-muted)]">No Google Fonts families match.</p>
{/if}
