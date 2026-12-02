<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { Diagnostic } from "#lib/ts/api";
  import { editorSettingsStore } from "#lib/ts/editor/settings";

  interface Props {
    errors: Diagnostic[];
    onopen?: (error: Diagnostic) => void;
  }

  let { errors, onopen }: Props = $props();

  const SHOW_DELAY_MS = 600;
  const PACKAGE_FILE = "@package";

  let visible = $state(false);
  let expanded = $state($editorSettingsStore.errorBar === "details");
  const hasErrors = $derived(errors.length > 0);

  $effect(() => {
    if (!hasErrors) {
      visible = false;
      return;
    }
    const timer = setTimeout(() => (visible = true), SHOW_DELAY_MS);
    return () => clearTimeout(timer);
  });

  function canOpen(error: Diagnostic) {
    return onopen !== undefined && error.offset !== null;
  }

  function place(error: Diagnostic) {
    const file = error.file === PACKAGE_FILE ? "In a package" : error.file;
    return [file, error.line ? `line ${error.line}` : null].filter(Boolean).join(", ");
  }

  function openFirst() {
    if (canOpen(errors[0])) onopen?.(errors[0]);
    else expanded = !expanded;
  }
</script>

{#snippet details(error: Diagnostic)}
  <span class="block break-words text-[13px] text-[var(--color-ink)]">{error.message}</span>
  {#if place(error)}
    <span class="mt-0.5 block text-xs text-[var(--color-ink-muted)]">{place(error)}</span>
  {/if}
  {#if error.excerpt}
    <code class="mt-2 block overflow-x-auto whitespace-pre rounded bg-[var(--color-surface-sunken)] px-2 pb-2 pt-1.5 font-mono text-xs text-[var(--color-ink)]">{error.excerpt.before}<span class="underline decoration-[var(--color-danger)] decoration-wavy underline-offset-4">{error.excerpt.marked}</span>{error.excerpt.after}</code>
  {/if}
  {#each error.hints as hint}
    <span class="mt-1.5 flex items-start gap-1.5 text-xs text-[var(--color-ink-muted)]">
      <Icon icon="ph:lightbulb" class="mt-px shrink-0 text-sm" />
      <span class="min-w-0 break-words">{hint}</span>
    </span>
  {/each}
{/snippet}

{#if visible && hasErrors && $editorSettingsStore.errorBar !== "hidden"}
  <div role="status" class="w-full shrink-0 border-t border-[var(--color-line)] bg-[var(--color-surface)]">
    <div class="flex items-center gap-2 px-3 py-1.5">
      <Icon icon="ph:warning-circle" class="shrink-0 text-base text-[var(--color-danger)]" />
      {#if expanded}
        <span class="min-w-0 flex-1 text-[13px] font-semibold">{errors.length === 1 ? "1 error" : `${errors.length} errors`}</span>
      {:else}
        <button
          class="flex min-w-0 flex-1 items-baseline gap-2 text-left text-[13px] hover:underline"
          title={canOpen(errors[0]) ? "Go to the error" : "Show details"}
          onclick={openFirst}
        >
          <span class="min-w-0 truncate">{errors[0].message}</span>
          {#if errors[0].line}
            <span class="shrink-0 text-xs text-[var(--color-ink-muted)]">Line {errors[0].line}</span>
          {/if}
        </button>
        {#if errors.length > 1}
          <span class="chip bg-[var(--color-surface-sunken)] text-[var(--color-ink-muted)]">+{errors.length - 1}</span>
        {/if}
      {/if}
      <button
        class="icon-btn icon-btn-sm"
        aria-expanded={expanded}
        aria-label={expanded ? "Hide error details" : "Show error details"}
        onclick={() => (expanded = !expanded)}
      >
        <Icon icon={expanded ? "ph:caret-down" : "ph:caret-up"} />
      </button>
    </div>
    {#if expanded}
      <ul class="scroll-thin max-h-[35vh] divide-y divide-[var(--color-line)] overflow-y-auto border-t border-[var(--color-line)]">
        {#each errors as error}
          <li>
            {#if canOpen(error)}
              <button class="block w-full px-3 pb-5 pt-3 text-left hover:bg-[var(--color-surface-sunken)]" title="Go to the error" onclick={() => onopen?.(error)}>
                {@render details(error)}
              </button>
            {:else}
              <div class="px-3 pb-5 pt-3">{@render details(error)}</div>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  </div>
{/if}
