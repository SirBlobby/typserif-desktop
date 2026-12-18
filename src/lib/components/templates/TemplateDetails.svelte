<script lang="ts">
  import Icon from "@iconify/svelte";
  import { untrack } from "svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import TemplateThumbnail from "./TemplateThumbnail.svelte";
  import TemplateAuthorsEditor from "./TemplateAuthorsEditor.svelte";
  import { focusOnMount } from "#lib/ts/focus-on-mount";
  import {
    categoryLabel,
    loadSavedAuthors,
    saveAuthors,
    templateTitle,
    universeUrl,
    type CreatedKind,
    type TemplateAuthor,
    type TemplateLayout,
    type UniverseTemplate,
  } from "#lib/ts/templates";

  let {
    template,
    layout = null,
    title = $bindable(),
    authors = $bindable(),
    kind = $bindable(),
    oncreate,
  }: {
    template: UniverseTemplate;
    layout?: TemplateLayout | null;
    title: string;
    authors: TemplateAuthor[];
    kind?: CreatedKind;
    oncreate: () => void;
  } = $props();

  const kindOptions: { value: CreatedKind; label: string }[] = [
    { value: "document", label: "Document" },
    { value: "project", label: "Project" },
  ];

  const leftOutFiles = $derived(layout && kind === "document" ? layout.files - 1 : 0);

  untrack(() => {
    if (!title) title = templateTitle(template);
    if (authors.length === 0) authors = loadSavedAuthors();
  });

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!title.trim()) return;
    saveAuthors(authors.filter((author) => author.name.trim()));
    oncreate();
  }
</script>

<div class="grid gap-5 sm:grid-cols-[12rem_1fr]">
  <TemplateThumbnail {template} class="aspect-[3/4] w-full rounded-md border border-[var(--color-line)]" />

  <div class="flex min-w-0 flex-col gap-3">
    <p class="text-sm">{template.description}</p>

    <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1.5 text-xs">
      <dt class="text-[var(--color-ink-muted)]">Package</dt>
      <dd class="font-mono">@{template.namespace ?? "preview"}/{template.name}:{template.version}</dd>
      {#if template.authors.length > 0}
        <dt class="text-[var(--color-ink-muted)]">By</dt>
        <dd>{template.authors.join(", ")}</dd>
      {/if}
      {#if template.categories.length > 0}
        <dt class="text-[var(--color-ink-muted)]">Type</dt>
        <dd>{template.categories.map(categoryLabel).join(", ")}</dd>
      {/if}
    </dl>

    {#if !template.namespace}
      <button
        type="button"
        onclick={() => openUrl(universeUrl(template))}
        class="flex items-center gap-1 self-start text-xs text-[var(--color-accent)] hover:underline"
      >
        View on Typst Universe <Icon icon="ph:arrow-square-out" class="text-sm" />
      </button>
    {/if}

    <form id="template-create-form" onsubmit={submit} class="mt-auto flex flex-col gap-1.5 pt-2 text-xs">
      <label for="template-title" class="font-medium text-[var(--color-ink-muted)]">Name</label>
      <input id="template-title" use:focusOnMount bind:value={title} maxlength="200" class="field text-sm" />
      {#if layout?.can_be_document}
        <span class="mt-2 font-medium text-[var(--color-ink-muted)]">Create as</span>
        <div class="flex self-start rounded-lg bg-[var(--color-surface-sunken)] p-0.5 font-medium" role="group" aria-label="Create as">
          {#each kindOptions as option (option.value)}
            <button
              type="button"
              onclick={() => (kind = option.value)}
              aria-pressed={kind === option.value}
              class="rounded-md px-3 py-1.5 transition {kind === option.value
                ? 'bg-[var(--color-surface)] text-[var(--color-ink)] shadow-sm'
                : 'text-[var(--color-ink-muted)] hover:text-[var(--color-ink)]'}"
            >
              {option.label}
            </button>
          {/each}
        </div>
        {#if leftOutFiles > 0}
          <p class="text-[var(--color-ink-muted)]">
            A document holds only the main file, so the template's {leftOutFiles === 1 ? "other file is" : `${leftOutFiles} other files are`} left out.
          </p>
        {/if}
      {/if}
      <div class="mt-2">
        <TemplateAuthorsEditor bind:authors />
      </div>
    </form>
  </div>
</div>
