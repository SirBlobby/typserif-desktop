<script lang="ts">
  import { platformKeys } from "#lib/ts/platform";
  import { onDestroy } from "svelte";
  import Icon from "@iconify/svelte";
  import { focusModeStore, goalProgress, MAX_GOAL_WORDS, setWritingGoal, writingGoalsStore } from "#lib/ts/editor/writing-goals";

  let { goalKey, words }: { goalKey: string; words: number } = $props();

  let editing = $state(false);
  let container = $state<HTMLDivElement | null>(null);
  let goalInput = $state("");

  let goal = $derived($writingGoalsStore[goalKey] ?? 0);
  let progress = $derived(goalProgress(words, goal));
  let reached = $derived(goal > 0 && words >= goal);

  function openEditor(event: MouseEvent) {
    event.stopPropagation();
    goalInput = goal ? String(goal) : "";
    editing = !editing;
  }

  function save(event: SubmitEvent) {
    event.preventDefault();
    setWritingGoal(goalKey, Number(goalInput));
    editing = false;
  }

  function toggleFocusShortcut(event: KeyboardEvent) {
    const commandKey = event.ctrlKey || event.metaKey;
    if (!commandKey || !event.shiftKey || event.key !== "Enter") return;
    event.preventDefault();
    focusModeStore.update((focused) => !focused);
  }

  onDestroy(() => focusModeStore.set(false));
</script>

<svelte:window onkeydown={toggleFocusShortcut} onclick={(event) => { if (!container?.contains(event.target as Node)) editing = false; }} />

<div bind:this={container} class="relative flex shrink-0 items-center gap-1">
  <button class="flex items-center gap-1.5 rounded px-1.5 py-0.5 text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]" onclick={openEditor} title={goal ? "Change the word goal" : "Set a word goal"}>
    <Icon icon={reached ? "ph:flag-checkered" : "ph:flag"} class="text-sm {reached ? 'text-[var(--color-success)]' : ''}" />
    {#if goal}
      <span class="tabular-nums">{words.toLocaleString()} / {goal.toLocaleString()}</span>
      <span class="h-1.5 w-14 overflow-hidden rounded-full bg-[var(--color-surface-sunken)]" aria-hidden="true">
        <span class="block h-full rounded-full {reached ? 'bg-[var(--color-success)]' : 'bg-[var(--color-accent)]'}" style="width: {progress * 100}%"></span>
      </span>
    {:else}
      <span>Word goal</span>
    {/if}
  </button>
  <button class="flex items-center gap-1 rounded px-1.5 py-0.5 hover:bg-[var(--color-surface-sunken)] {$focusModeStore ? 'text-[var(--color-accent)]' : 'text-[var(--color-ink-muted)]'}" onclick={() => focusModeStore.update((focused) => !focused)} title={platformKeys("Focus mode (Ctrl+Shift+Enter)")}>
    <Icon icon={$focusModeStore ? "ph:corners-in" : "ph:corners-out"} class="text-sm" />
    {$focusModeStore ? "Leave focus" : "Focus"}
  </button>
  {#if editing}
    <form onsubmit={save} class="menu absolute right-0 top-full z-50 mt-1 flex w-56 flex-col gap-2 p-3">
      <label class="text-xs font-semibold" for="writing-goal">Word goal for this document</label>
      <input id="writing-goal" type="number" min="1" max={MAX_GOAL_WORDS} bind:value={goalInput} placeholder="2000" class="field field-sm" />
      <div class="flex justify-end gap-2">
        {#if goal}<button type="button" class="btn" onclick={() => { setWritingGoal(goalKey, null); editing = false; }}>Remove</button>{/if}
        <button type="submit" class="btn btn-primary">Save</button>
      </div>
    </form>
  {/if}
</div>
