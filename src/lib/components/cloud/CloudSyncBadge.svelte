<script lang="ts">
  import Icon from "@iconify/svelte";

  let { syncState }: { syncState: "synced" | "pending" | null } = $props();
</script>

{#if syncState}
  <span
    class="chip h-5 shrink-0 rounded-sm border border-[var(--color-line-strong)] bg-[var(--color-surface-raised)] px-1.5 text-[10px] font-semibold text-[var(--color-ink)]"
    title={syncState === "pending" ? "Local changes not yet synced" : "On this device and up to date"}
  >
    <Icon icon={syncState === "pending" ? "ph:cloud-arrow-up" : "ph:laptop"} class="text-xs {syncState === 'pending' ? 'text-[var(--color-accent)]' : 'text-[var(--color-success)]'}" />
    {syncState === "pending" ? "Unsynced" : "On device"}
  </span>
{/if}
