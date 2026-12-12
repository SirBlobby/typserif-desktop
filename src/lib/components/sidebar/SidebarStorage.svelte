<script lang="ts">
  import Icon from "@iconify/svelte";
  import * as api from "#lib/ts/api";
  import { activeCloudSpace } from "#lib/ts/cloud-spaces";
  import { formatBytes } from "#lib/ts/git";
  import { app } from "#lib/ts/state.svelte";

  let { collapsed }: { collapsed: boolean } = $props();

  let storage = $state<api.CloudStorage | null>(null);
  let shownSpace: string | null = null;

  const used = $derived(storage?.total_size_bytes ?? 0);
  const quota = $derived(storage?.quota_bytes ?? 0);
  const percent = $derived(quota > 0 ? Math.min(100, (used / quota) * 100) : 0);
  const isFull = $derived(quota > 0 && used >= quota);
  const label = $derived(quota > 0 ? `${formatBytes(used)} of ${formatBytes(quota)}` : `${formatBytes(used)} used`);
  const spaceName = $derived(activeCloudSpace()?.name ?? "Cloud storage");
  const breakdown = $derived(
    storage
      ? [
          ["Documents", storage.documents_size_bytes],
          ["Files", storage.files_size_bytes],
          ["Projects", storage.projects_size_bytes],
          ["Fonts", storage.fonts_size_bytes],
          ["Trash", storage.trash_size_bytes],
        ]
          .map(([name, bytes]) => `${name} ${formatBytes(Number(bytes))}`)
          .join(" · ")
      : "",
  );

  $effect(() => {
    const space = app.cloudSpace;
    void app.cloudDocuments;
    void app.cloudFiles;
    if (!app.account || shownSpace !== space) storage = null;
    shownSpace = space;
    if (!app.account) return;
    let cancelled = false;
    api.cloudStorage().then(
      (loaded) => {
        if (!cancelled) storage = loaded;
      },
      () => {},
    );
    return () => {
      cancelled = true;
    };
  });
</script>

{#if storage && collapsed}
  <div class="flex justify-center py-1.5 {isFull ? 'text-[var(--color-danger)]' : 'text-[var(--color-ink-muted)]'}" title="{spaceName}: {label}. {breakdown}">
    <Icon icon="ph:hard-drives" class="text-base" />
  </div>
{:else if storage}
  <div class="px-1 text-[11px] text-[var(--color-ink-muted)]" title={breakdown}>
    <div class="flex justify-between gap-2">
      <span class="truncate">{spaceName}</span>
      <span class="shrink-0 tabular-nums {isFull ? 'text-[var(--color-danger)]' : ''}">{label}</span>
    </div>
    {#if quota > 0}
      <div class="mt-1.5 h-1 overflow-hidden rounded-full bg-[var(--color-surface-sunken)]">
        <div class="h-full rounded-full {isFull ? 'bg-[var(--color-danger)]' : 'bg-[var(--color-accent)]'}" style="width: {percent}%;"></div>
      </div>
    {/if}
  </div>
{/if}
