<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { Snippet } from "svelte";
  import type { CreateOption } from "#lib/ts/menu-actions";
  import CreateMenu from "./CreateMenu.svelte";

  interface Crumb {
    key: string;
    label: string;
    icon?: string;
  }

  interface Props {
    title: string;
    crumbs: Crumb[];
    showActions?: boolean;
    loading?: boolean;
    dropTarget: string | null;
    uploadLabel: string;
    createOptions: CreateOption[];
    controls?: Snippet;
    onnavigate: (key: string) => void;
    ondragovercrumb: (event: DragEvent, key: string) => void;
    ondragleavecrumb: (key: string) => void;
    ondropcrumb: (event: DragEvent, key: string) => void;
    onnewdocument: () => void;
    onupload: () => void;
  }

  let {
    title,
    crumbs,
    showActions = true,
    loading = false,
    dropTarget,
    uploadLabel,
    createOptions,
    controls,
    onnavigate,
    ondragovercrumb,
    ondragleavecrumb,
    ondropcrumb,
    onnewdocument,
    onupload,
  }: Props = $props();
</script>

<header class="mb-6">
  {#if crumbs.length > 0}
    <nav class="mb-2 flex flex-wrap items-center gap-1 text-xs text-[var(--color-ink-muted)]" aria-label="Folder path">
      {#each crumbs as crumb, index (crumb.key)}
        {#if index > 0}
          <span class="opacity-50">/</span>
        {/if}
        <button
          class="flex items-center gap-1 rounded px-1.5 py-0.5 transition-colors hover:text-[var(--color-ink)]
            {dropTarget === crumb.key ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : ''}"
          onclick={() => onnavigate(crumb.key)}
          ondragover={(event) => ondragovercrumb(event, crumb.key)}
          ondragleave={() => ondragleavecrumb(crumb.key)}
          ondrop={(event) => ondropcrumb(event, crumb.key)}
        >
          {#if crumb.icon}<Icon icon={crumb.icon} class="shrink-0 text-sm" />{/if}
          <span class="max-w-48 truncate">{crumb.label}</span>
        </button>
      {/each}
    </nav>
  {/if}

  <div class="flex flex-col gap-4 lg:flex-row lg:items-center lg:justify-between">
    <div class="flex min-w-0 items-center gap-2.5">
      <h1 class="min-w-0 truncate text-2xl font-bold text-[var(--color-ink)]">{title}</h1>
      {#if loading}
        <Icon icon="mdi:loading" class="shrink-0 animate-spin text-lg text-[var(--color-accent)]" />
      {/if}
    </div>

    <div class="flex flex-wrap items-center gap-2">
      {@render controls?.()}

      {#if controls && showActions}
        <div class="mx-1 h-6 w-px bg-[var(--color-line)]"></div>
      {/if}

      {#if showActions}
        <button class="btn btn-secondary btn-lg bg-[var(--color-surface)]" onclick={onupload}>
          <Icon icon="mdi:tray-arrow-up" class="text-lg" />
          {uploadLabel}
        </button>
        <CreateMenu options={createOptions} {onnewdocument} />
      {/if}
    </div>
  </div>
</header>
