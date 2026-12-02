<script lang="ts">
  import Icon from "@iconify/svelte";
  import { dialogs } from "#lib/ts/page/dialogs.svelte";
  import { app, clearMessages } from "#lib/ts/state.svelte";
</script>

{#if app.download}
  {@const progress = app.download}
  <div
    class="flex shrink-0 items-center gap-3 border-b border-[var(--color-line)] bg-[var(--color-surface)] px-4 py-2"
  >
    <Icon
      icon={progress.done ? "ph:check-circle" : "ph:cloud-arrow-down"}
      class="shrink-0 text-base {progress.done
        ? 'text-[var(--color-success)]'
        : 'text-[var(--color-accent)]'}"
    />

    <span class="shrink-0 text-xs">
      {progress.done ? "Downloaded" : "Downloading"}
      <span class="font-medium">{progress.label}</span>
    </span>

    <div
      class="h-1 min-w-0 flex-1 overflow-hidden rounded-full bg-[var(--color-surface-sunken)]"
    >
      <div
        class="h-full rounded-full transition-all duration-200
          {progress.done
          ? 'bg-[var(--color-success)]'
          : 'bg-[var(--color-accent)]'}"
        style="width: {progress.total > 0
          ? Math.round((progress.current / progress.total) * 100)
          : 0}%"
      ></div>
    </div>

    {#if progress.total > 1}
      <span
        class="shrink-0 tabular-nums text-[10px] text-[var(--color-ink-muted)]"
      >
        {progress.current} of {progress.total} files
      </span>
    {/if}
  </div>
{/if}

{#if app.status || app.error}
  <div
    class="flex shrink-0 items-center gap-2 border-b px-4 py-1.5 text-xs
      {app.error
      ? 'border-[var(--color-danger)]/25 bg-[var(--color-danger)]/8 text-[var(--color-danger)]'
      : 'border-[var(--color-success)]/25 bg-[var(--color-success)]/8 text-[var(--color-success)]'}"
  >
    <Icon icon={app.error ? "ph:warning-circle" : "ph:check-circle"} />
    <span class="flex-1">{app.error || app.status}</span>
    {#if app.conflicts.length > 0}
      <button
        class="btn h-6 border-current px-2"
        onclick={() => (dialogs.current = { kind: "conflicts" })}
      >
        Resolve
      </button>
    {/if}
    <button class="icon-btn icon-btn-sm text-current hover:bg-current/10 hover:text-current" onclick={clearMessages} aria-label="Dismiss">
      <Icon icon="ph:x" />
    </button>
  </div>
{/if}
