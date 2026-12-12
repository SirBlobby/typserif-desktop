<script lang="ts">
  import Icon from "@iconify/svelte";
  import { onMount } from "svelte";
  import ConfirmModal from "../ConfirmModal.svelte";
  import PromptModal from "../PromptModal.svelte";
  import ImportDialog from "./ImportDialog.svelte";
  import LibraryNav from "./LibraryNav.svelte";
  import LookupDialog from "./LookupDialog.svelte";
  import ReferenceEditor from "./ReferenceEditor.svelte";
  import ReferenceList from "./ReferenceList.svelte";
  import { app, serverHas, setStatus } from "#lib/ts/state.svelte";
  import {
    createCollection,
    deleteCollection,
    errorMessage,
    availableLibraries,
    fetchLibrary,
    matchesQuery,
    DEVICE_LIBRARY,
    removeReferences,
    renameCollection,
    saveLibraryAs,
    setCollectionMembership,
    type LibraryView,
    type ReferenceCollection,
    type ReferenceItem,
    type ReferenceLibrary,
  } from "#lib/ts/references";

  type Dialog =
    | { kind: "edit"; item: ReferenceItem | null }
    | { kind: "lookup" }
    | { kind: "import" }
    | { kind: "new-collection" }
    | { kind: "rename-collection"; collection: ReferenceCollection }
    | { kind: "delete-collection"; collection: ReferenceCollection }
    | { kind: "delete-items" }
    | null;

  let libraries = $state<ReferenceLibrary[]>([]);
  let library = $state(DEVICE_LIBRARY);
  let cloudError = $state("");
  let view = $state<LibraryView | null>(null);
  let collection = $state<string | null>(null);
  let query = $state("");
  let selected = $state(new Set<string>());
  let dialog = $state<Dialog>(null);
  let addMenuOpen = $state(false);
  let error = $state("");

  const canEdit = $derived(view?.can_edit ?? false);
  const inCollection = $derived((view?.items ?? []).filter((item) => collection === null || item.collections.includes(collection)));
  const shown = $derived(inCollection.filter((item) => matchesQuery(item, query)));
  const counts = $derived.by(() => {
    const result: Record<string, number> = { all: view?.items.length ?? 0 };
    for (const item of view?.items ?? []) for (const id of item.collections) result[id] = (result[id] ?? 0) + 1;
    return result;
  });
  const selectedIds = $derived([...selected]);
  const libraryName = $derived(libraries.find((entry) => entry.id === library)?.name ?? "References");

  async function load() {
    error = "";
    try {
      const loaded = await fetchLibrary(library);
      view = loaded;
      if (collection && !loaded.collections.some((entry) => entry.id === collection)) collection = null;
      selected = new Set([...selected].filter((id) => loaded.items.some((item) => item.id === id)));
    } catch (err) {
      error = errorMessage(err);
    }
  }

  async function run(action: () => Promise<unknown>) {
    error = "";
    try {
      await action();
    } catch (err) {
      error = errorMessage(err);
    }
    await load();
  }

  function selectLibrary(id: string) {
    library = id;
    collection = null;
    selected = new Set();
    view = null;
    load();
  }

  function addToCollection(collectionId: string) {
    if (collectionId) run(() => setCollectionMembership(library, collectionId, selectedIds, true));
  }

  function copyKeys() {
    const keys = (view?.items ?? []).filter((item) => selected.has(item.id)).map((item) => item.citation_key);
    navigator.clipboard?.writeText(keys.join(", "));
    setStatus(`Copied ${keys.length} citation ${keys.length === 1 ? "key" : "keys"}`);
  }

  async function exportBibtex() {
    try {
      const destination = await saveLibraryAs(library, collection);
      if (destination) setStatus(`Saved the references to ${destination}`);
    } catch (err) {
      error = errorMessage(err);
    }
  }

  function chooseAdd(next: Dialog) {
    addMenuOpen = false;
    dialog = next;
  }

  onMount(async () => {
    const available = await availableLibraries(app.account !== null, serverHas("references"));
    libraries = available.libraries;
    cloudError = available.cloudError;
    await load();
  });
</script>

<svelte:window
  onclick={(event) => {
    if (!(event.target as HTMLElement).closest("[data-reference-add]")) addMenuOpen = false;
  }}
/>

<div class="flex h-full min-w-0 bg-[var(--color-surface-muted)]">
  <LibraryNav
    {libraries}
    {library}
    collections={view?.collections ?? []}
    {collection}
    {counts}
    {canEdit}
    onSelectLibrary={selectLibrary}
    onSelectCollection={(id) => {
      collection = id;
      selected = new Set();
    }}
    onCreateCollection={() => (dialog = { kind: "new-collection" })}
    onRenameCollection={(entry) => (dialog = { kind: "rename-collection", collection: entry })}
    onDeleteCollection={(entry) => (dialog = { kind: "delete-collection", collection: entry })}
  />

  <main class="flex min-w-0 flex-1 flex-col">
    <header class="flex flex-wrap items-center gap-3 border-b border-[var(--color-line)] px-6 py-4">
      <div class="min-w-0 flex-1">
        <h1 class="truncate text-xl font-bold text-[var(--color-ink)]">{libraryName}</h1>
        <p class="text-xs text-[var(--color-ink-muted)]">Keep references on this device{app.account ? " or in Typserif" : ""} and add them to any document or project from Citations.</p>
      </div>
      <div class="relative">
        <Icon icon="mdi:magnify" class="absolute left-3 top-1/2 -translate-y-1/2 text-[var(--color-ink-muted)]" />
        <input type="search" bind:value={query} placeholder="Search title, author, year, key" aria-label="Search references" class="field w-64 pl-9" />
      </div>
      <button class="btn btn-secondary" onclick={exportBibtex}>
        <Icon icon="mdi:download" /> Export .bib
      </button>
      {#if canEdit}
        <div class="relative" data-reference-add>
          <button class="btn btn-primary" aria-haspopup="menu" aria-expanded={addMenuOpen} onclick={() => (addMenuOpen = !addMenuOpen)}>
            <Icon icon="mdi:plus" /> Add <Icon icon="mdi:chevron-down" />
          </button>
          {#if addMenuOpen}
            <div role="menu" class="absolute right-0 top-full z-30 mt-1 w-56 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] py-1 shadow-lg">
              <button role="menuitem" class="flex w-full items-center gap-2 px-3 py-2 text-left text-sm hover:bg-[var(--color-surface-sunken)]" onclick={() => chooseAdd({ kind: "lookup" })}><Icon icon="mdi:magnify" /> By DOI, arXiv or PubMed</button>
              <button role="menuitem" class="flex w-full items-center gap-2 px-3 py-2 text-left text-sm hover:bg-[var(--color-surface-sunken)]" onclick={() => chooseAdd({ kind: "edit", item: null })}><Icon icon="mdi:pencil-outline" /> Enter by hand</button>
              <button role="menuitem" class="flex w-full items-center gap-2 px-3 py-2 text-left text-sm hover:bg-[var(--color-surface-sunken)]" onclick={() => chooseAdd({ kind: "import" })}><Icon icon="mdi:tray-arrow-down" /> Import a file</button>
            </div>
          {/if}
        </div>
      {/if}
    </header>

    {#if selected.size && canEdit}
      <div class="flex flex-wrap items-center gap-2 border-b border-[var(--color-line)] bg-[var(--color-surface)] px-6 py-2 text-sm">
        <span class="font-medium">{selected.size} selected</span>
        {#if view?.collections.length}
          <select
            class="field field-sm w-auto"
            aria-label="Add to collection"
            onchange={(event) => {
              addToCollection(event.currentTarget.value);
              event.currentTarget.value = "";
            }}
          >
            <option value="">Add to collection...</option>
            {#each view.collections as entry (entry.id)}
              <option value={entry.id}>{entry.name}</option>
            {/each}
          </select>
        {/if}
        {#if collection}
          {@const current = collection}
          <button class="btn btn-ghost" onclick={() => run(() => setCollectionMembership(library, current, selectedIds, false))}>Remove from collection</button>
        {/if}
        <button class="btn btn-ghost" onclick={copyKeys}>Copy keys</button>
        <button class="btn btn-ghost text-[var(--color-danger)]" onclick={() => (dialog = { kind: "delete-items" })}>Delete</button>
        <button class="btn btn-ghost ml-auto text-[var(--color-ink-muted)]" onclick={() => (selected = new Set())}>Clear selection</button>
      </div>
    {/if}

    {#if error}
      <p class="px-6 py-2 text-sm text-[var(--color-danger)]" role="alert">{error}</p>
    {/if}
    {#if cloudError}
      <p class="px-6 py-2 text-xs text-[var(--color-ink-muted)]" role="status">{cloudError}</p>
    {/if}

    <div class="scroll-thin min-h-0 flex-1 overflow-y-auto bg-[var(--color-surface)]">
      {#if !view}
        <div class="flex min-h-[40vh] items-center justify-center text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin text-3xl" /></div>
      {:else if view.items.length === 0}
        <div class="flex min-h-[50vh] flex-col items-center justify-center px-6 text-center">
          <Icon icon="ph:quotes" class="mb-4 text-5xl text-[var(--color-ink-muted)]" />
          <h2 class="mb-1 text-lg font-semibold">No references yet</h2>
          <p class="max-w-sm text-sm text-[var(--color-ink-muted)]">Add one by DOI, arXiv or PubMed, type one in, or import a BibTeX, RIS or CSL JSON file.</p>
        </div>
      {:else if shown.length === 0}
        <p class="py-12 text-center text-sm text-[var(--color-ink-muted)]">No references match.</p>
      {:else}
        <ReferenceList items={shown} bind:selected {canEdit} onOpen={(item) => (dialog = { kind: "edit", item })} />
      {/if}
    </div>
  </main>
</div>

{#if dialog?.kind === "edit"}
  <ReferenceEditor {library} item={dialog.item} collectionId={collection} onSaved={load} onclose={() => (dialog = null)} />
{:else if dialog?.kind === "lookup"}
  <LookupDialog {library} collectionId={collection} onAdded={load} onclose={() => (dialog = null)} />
{:else if dialog?.kind === "import"}
  <ImportDialog {library} collections={view?.collections ?? []} onimported={load} onclose={() => (dialog = null)} />
{:else if dialog?.kind === "new-collection"}
  <PromptModal
    title="New collection"
    label="Name"
    icon="mdi:folder-plus-outline"
    onsubmit={(name) => {
      dialog = null;
      run(() => createCollection(library, name));
    }}
    onclose={() => (dialog = null)}
  />
{:else if dialog?.kind === "rename-collection"}
  {@const target = dialog.collection}
  <PromptModal
    title="Rename collection"
    label="Name"
    value={target.name}
    confirmLabel="Rename"
    onsubmit={(name) => {
      dialog = null;
      run(() => renameCollection(library, target.id, name));
    }}
    onclose={() => (dialog = null)}
  />
{:else if dialog?.kind === "delete-collection"}
  {@const target = dialog.collection}
  <ConfirmModal
    title="Delete {target.name}?"
    message="The references stay in the library. Files synced from this collection stop updating."
    onconfirm={() => {
      dialog = null;
      run(() => deleteCollection(library, target.id));
    }}
    onclose={() => (dialog = null)}
  />
{:else if dialog?.kind === "delete-items"}
  <ConfirmModal
    title="Delete {selected.size} {selected.size === 1 ? 'reference' : 'references'}?"
    message="They are removed from this library."
    onconfirm={() => {
      dialog = null;
      const ids = selectedIds;
      selected = new Set();
      run(() => removeReferences(library, ids));
    }}
    onclose={() => (dialog = null)}
  />
{/if}
