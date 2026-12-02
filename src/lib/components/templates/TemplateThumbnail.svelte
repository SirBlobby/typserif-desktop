<script lang="ts">
  import Icon from "@iconify/svelte";
  import { fetchServerThumbnail, type UniverseTemplate } from "#lib/ts/templates";

  let { template, class: className = "" }: { template: UniverseTemplate; class?: string } = $props();

  let failed = $state(false);
  let serverImage = $state<string | null>(null);
  const source = $derived(template.namespace ? serverImage : template.thumbnail_url);

  $effect(() => {
    serverImage = null;
    if (!template.namespace || template.thumbnail_url === null) return;
    let cancelled = false;
    fetchServerThumbnail(template).then(
      (image) => {
        if (!cancelled) serverImage = image;
      },
      () => {},
    );
    return () => {
      cancelled = true;
    };
  });
</script>

<div class="flex items-start justify-center overflow-hidden bg-[var(--color-surface-sunken)] {className}">
  {#if source && !failed}
    <img
      src={source}
      alt="Preview of {template.name}"
      loading="lazy"
      decoding="async"
      class="h-full w-full object-cover object-top"
      onerror={() => (failed = true)}
    />
  {:else}
    <div class="flex h-full w-full items-center justify-center text-[var(--color-ink-muted)]">
      <Icon icon="ph:file-text" class="text-4xl opacity-60" />
    </div>
  {/if}
</div>
