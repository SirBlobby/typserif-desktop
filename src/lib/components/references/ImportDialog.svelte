<script lang="ts">
  import Icon from "@iconify/svelte";
  import Modal from "#lib/components/Modal.svelte";
  import ImportReview from "./ImportReview.svelte";
  import { applyImport, errorMessage, previewImport, type ImportDiff, type ReferenceCollection } from "#lib/ts/references";

  interface Props {
    library: string;
    collections: ReferenceCollection[];
    onimported: () => void;
    onclose: () => void;
  }

  let { library, collections, onimported, onclose }: Props = $props();

  let diff = $state<ImportDiff | null>(null);
  let busy = $state(false);
  let error = $state("");
  let summary = $state("");
  let targetCollection = $state("");
  let selectedNew = $state(new Set<number>());
  let selectedChanged = $state(new Set<number>());
  let selectedRemoved = $state(new Set<string>());

  const chosenCount = $derived(selectedNew.size + selectedChanged.size + selectedRemoved.size);

  async function chooseFile(event: Event) {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    busy = true;
    error = "";
    try {
      const result = await previewImport(library, file.name, await file.text());
      selectedNew = new Set(result.entries.flatMap((entry, index) => (entry.status === "new" ? [index] : [])));
      selectedChanged = new Set(result.entries.flatMap((entry, index) => (entry.status === "changed" ? [index] : [])));
      selectedRemoved = new Set();
      diff = result;
    } catch (err) {
      error = errorMessage(err);
    }
    busy = false;
  }

  async function apply() {
    if (!diff) return;
    busy = true;
    error = "";
    try {
      const entries = diff.entries;
      const result = await applyImport(library, {
        add: [...selectedNew].map((index) => entries[index].incoming),
        update: [...selectedChanged].map((index) => ({ item_id: entries[index].item_id ?? "", incoming: entries[index].incoming })),
        remove: [...selectedRemoved],
        collection_id: targetCollection || null,
      });
      const total = result.added + result.updated + result.removed;
      summary = `Added ${result.added}, updated ${result.updated} and removed ${result.removed} ${total === 1 ? "reference" : "references"}.`;
      onimported();
    } catch (err) {
      error = errorMessage(err);
    }
    busy = false;
  }
</script>

<Modal title="Import references" icon="mdi:tray-arrow-down" width="max-w-2xl" {onclose}>
  {#if summary}
    <p class="flex items-center gap-2 text-sm text-[var(--color-success)]" role="status"><Icon icon="mdi:check-circle" /> {summary}</p>
  {:else if diff}
    <p class="mb-2 text-xs text-[var(--color-ink-muted)]">Choose what to bring into your library. Nothing changes until you import.</p>
    <ImportReview {diff} bind:selectedNew bind:selectedChanged bind:selectedRemoved />
    {#if collections.length}
      <label class="mt-3 flex items-center gap-2 text-sm">
        <span class="text-[var(--color-ink-muted)]">Also put them in</span>
        <select bind:value={targetCollection} class="field w-auto">
          <option value="">No collection</option>
          {#each collections as collection (collection.id)}
            <option value={collection.id}>{collection.name}</option>
          {/each}
        </select>
      </label>
    {/if}
  {:else if busy}
    <p class="flex items-center gap-2 py-6 text-sm text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="animate-spin" /> Comparing with your library...</p>
  {:else}
    <label class="flex cursor-pointer flex-col items-center gap-2 rounded-md border-2 border-dashed border-[var(--color-line)] px-4 py-8 text-center text-sm hover:bg-[var(--color-surface-sunken)]">
      <Icon icon="mdi:file-upload-outline" class="text-3xl text-[var(--color-ink-muted)]" />
      <span class="font-medium text-[var(--color-ink)]">Choose a BibTeX, RIS or CSL JSON file</span>
      <span class="text-xs text-[var(--color-ink-muted)]">Exported from Zotero, Mendeley, EndNote, JabRef or any other reference manager. You see the differences before anything is added.</span>
      <input type="file" accept=".bib,.bibtex,.ris,.json,.txt" class="hidden" onchange={chooseFile} />
    </label>
  {/if}

  {#if error}
    <p class="mt-3 text-sm text-[var(--color-danger)]" role="alert">{error}</p>
  {/if}

  {#snippet footer()}
    <button class="btn btn-ghost" onclick={onclose}>{summary ? "Close" : "Cancel"}</button>
    {#if diff && !summary}
      <button class="btn btn-primary" onclick={apply} disabled={busy || chosenCount === 0}>
        {busy ? "Importing..." : `Import ${chosenCount} ${chosenCount === 1 ? "change" : "changes"}`}
      </button>
    {/if}
  {/snippet}
</Modal>
