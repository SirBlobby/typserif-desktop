<script lang="ts">
  import type { Snippet } from "svelte";

  let { name, email, children }: { name: string; email: string | null; children: Snippet } = $props();
</script>

<div class="flex items-center gap-2.5 py-1">
  <span class="flex h-7 w-7 shrink-0 items-center justify-center rounded-full bg-[var(--color-accent-soft)] text-xs font-bold text-[var(--color-accent)]">
    {name.charAt(0).toUpperCase()}
  </span>
  <div class="min-w-0 flex-1 text-xs">
    <p class="truncate font-medium">{name}</p>
    {#if email}<p class="truncate text-[var(--color-ink-muted)]">{email}</p>{/if}
  </div>
  {@render children()}
</div>
