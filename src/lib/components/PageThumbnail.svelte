<script lang="ts">
  import Icon from "@iconify/svelte";
  import { pagePicture } from "#lib/ts/thumbnail-image";

  interface Props {
    thumbnail: { kind: string; data: string } | null;
    name: string;
    fallbackIcon: string;
    fallbackClass?: string;
  }

  let {
    thumbnail,
    name,
    fallbackIcon,
    fallbackClass = "bg-[var(--color-accent-soft)] text-[var(--color-accent)]",
  }: Props = $props();

  let pageSource = $state<string | null>(null);

  $effect(() => {
    const svg = thumbnail?.kind === "svg" ? thumbnail.data : null;
    pageSource = null;
    if (!svg) return;
    let cancelled = false;
    pagePicture(svg).then((url) => {
      if (!cancelled) pageSource = url;
    });
    return () => {
      cancelled = true;
    };
  });

  const source = $derived(thumbnail?.kind === "svg" ? pageSource : (thumbnail?.data ?? null));
</script>

<div
  class="pointer-events-none relative flex h-40 w-full items-center justify-center overflow-hidden border-b border-[var(--color-line)] bg-[var(--color-surface-muted)]"
>
  {#if thumbnail?.kind === "svg" && source}
    <div class="flex h-full w-full items-start justify-center bg-white">
      <img src={source} alt={name} class="h-auto w-full" draggable="false" decoding="async" />
    </div>
  {:else if source}
    <img
      src={source}
      alt={name}
      class="h-full w-full object-cover"
      draggable="false" decoding="async"
    />
  {:else}
    <div class="rounded-xl p-3.5 {fallbackClass}">
      <Icon icon={fallbackIcon} class="text-3xl" />
    </div>
  {/if}
</div>
