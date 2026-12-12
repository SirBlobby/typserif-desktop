<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import type { EditorView } from "@codemirror/view";
  import BibliographyFilePicker from "./BibliographyFilePicker.svelte";
  import { insertText } from "#lib/ts/editor-actions";
  import { addLibraryItems, bibliographyFiles, citationMarkup } from "#lib/ts/citations";
  import { app, serverHas } from "#lib/ts/state.svelte";
  import {
    errorMessage,
    availableLibraries,
    fetchLibrary,
    matchesQuery,
    DEVICE_LIBRARY,
    referenceAuthors,
    referenceTitle,
    referenceYear,
    type LibraryView,
    type ReferenceItem,
    type ReferenceLibrary,
  } from "#lib/ts/references";

  interface Props {
    path: string;
    latex: boolean;
    view: EditorView | null;
    onchanged: () => void;
  }

  let { path, latex, view, onchanged }: Props = $props();

  const MAX_MATCHES = 8;

  let libraries = $state<ReferenceLibrary[]>([]);
  let libraryId = $state(DEVICE_LIBRARY);
  let library = $state<LibraryView | null>(null);
  let collectionId = $state("");
  let query = $state("");
  let files = $state<string[]>([]);
  let fileName = $state("references.bib");
  let busy = $state(false);
  let error = $state("");
  let notice = $state("");

  const inCollection = $derived((library?.items ?? []).filter((item) => !collectionId || item.collections.includes(collectionId)));
  const matches = $derived(inCollection.filter((item) => matchesQuery(item, query)).slice(0, MAX_MATCHES));

  async function loadLibrary() {
    library = await fetchLibrary(libraryId).catch(() => null);
    collectionId = "";
  }

  function withKey(item: ReferenceItem) {
    return { ...item.csl, "citation-key": item.citation_key };
  }

  async function addItems(items: ReferenceItem[], cite: boolean) {
    busy = true;
    error = "";
    notice = "";
    try {
      const added = await addLibraryItems(path, fileName, items.map(withKey));
      if (!files.includes(fileName)) files = [...files, fileName].sort();
      notice = added.length === 0 ? "Already in the file." : `Added ${added.length} ${added.length === 1 ? "reference" : "references"} to ${fileName}.`;
      if (cite && view && items[0]) {
        insertText(view, citationMarkup(items[0].citation_key, latex));
        view.focus();
      }
      if (added.length > 0) onchanged();
    } catch (err) {
      error = errorMessage(err);
    }
    busy = false;
  }

  onMount(async () => {
    try {
      const [available, found] = await Promise.all([availableLibraries(app.account !== null, serverHas("references")), bibliographyFiles(path)]);
      libraries = available.libraries;
      files = found;
      if (available.cloudError) error = available.cloudError;
      fileName = files.find((file) => file.toLowerCase().endsWith(".bib")) ?? fileName;
    } catch (err) {
      error = errorMessage(err);
    }
    await loadLibrary();
  });
</script>

<div class="flex flex-col gap-4">
  <div class="grid grid-cols-2 gap-2 text-xs">
    <label class="flex flex-col gap-1.5">
      <span class="font-medium text-[var(--color-ink-muted)]">Library</span>
      <select class="field" bind:value={libraryId} onchange={loadLibrary}>
        {#each libraries as entry (entry.id)}
          <option value={entry.id}>{entry.name}</option>
        {/each}
      </select>
    </label>
    <label class="flex flex-col gap-1.5">
      <span class="font-medium text-[var(--color-ink-muted)]">Collection</span>
      <select class="field" bind:value={collectionId}>
        <option value="">All references</option>
        {#each library?.collections ?? [] as entry (entry.id)}
          <option value={entry.id}>{entry.name}</option>
        {/each}
      </select>
    </label>
  </div>

  <BibliographyFilePicker {files} bind:value={fileName} defaultName="references.bib" />

  <div class="flex flex-col gap-1.5">
    <input type="search" bind:value={query} placeholder="Search title, author, year or key" aria-label="Search the library" class="field" />
    {#if library === null}
      <p class="py-3 text-center text-xs text-[var(--color-ink-muted)]">Loading the library...</p>
    {:else if matches.length === 0}
      <p class="py-3 text-center text-xs text-[var(--color-ink-muted)]">No references match. Add them from References in the sidebar.</p>
    {:else}
      <ul class="divide-y divide-[var(--color-line)] rounded-lg border border-[var(--color-line)]">
        {#each matches as item (item.id)}
          <li class="flex items-center gap-2 px-3 py-2">
            <div class="min-w-0 flex-1">
              <p class="truncate text-sm">{referenceTitle(item)}</p>
              <p class="truncate text-xs text-[var(--color-ink-muted)]">{[referenceAuthors(item.csl), referenceYear(item.csl)].filter(Boolean).join(" · ")} <span class="font-mono">{item.citation_key}</span></p>
            </div>
            <button class="btn btn-secondary" disabled={busy} onclick={() => addItems([item], true)}>
              <Icon icon="ph:quotes" /> Cite
            </button>
          </li>
        {/each}
      </ul>
    {/if}
  </div>

  {#if inCollection.length > 0}
    <button class="btn btn-ghost self-start" disabled={busy} onclick={() => addItems(inCollection, false)}>
      <Icon icon="mdi:tray-arrow-down" /> Add all {inCollection.length} to {fileName}
    </button>
  {/if}

  {#if notice}
    <p class="text-xs text-[var(--color-success)]">{notice}</p>
  {/if}
  {#if error}
    <p class="text-xs text-[var(--color-danger)]">{error}</p>
  {/if}
</div>
