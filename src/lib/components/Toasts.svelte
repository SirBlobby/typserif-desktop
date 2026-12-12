<script lang="ts">
  import Icon from "@iconify/svelte";
  import { dismissToast, runToastAction, toasts } from "#lib/ts/toasts.svelte";
</script>

<div class="pointer-events-none fixed bottom-4 left-1/2 z-[200] flex -translate-x-1/2 flex-col items-center gap-2" aria-live="polite">
  {#each toasts.list as toast (toast.id)}
    <div class="pointer-events-auto flex items-center gap-3 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface-raised)] px-4 py-2.5 text-sm text-[var(--color-ink)] shadow-xl">
      <span>{toast.message}</span>
      {#if toast.actionLabel}
        <button class="font-semibold text-[var(--color-accent)] underline-offset-2 hover:underline" onclick={() => runToastAction(toast)}>{toast.actionLabel}</button>
      {/if}
      <button class="text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]" aria-label="Dismiss" onclick={() => dismissToast(toast.id)}>
        <Icon icon="ph:x" class="text-sm" />
      </button>
    </div>
  {/each}
</div>
