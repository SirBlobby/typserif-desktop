<script lang="ts">
  import Icon from "@iconify/svelte";
  import Modal from "./Modal.svelte";
  import LanguagePicker from "./LanguagePicker.svelte";
  import type { DocumentLanguage } from "#lib/ts/document-language";
  import { pickFiles } from "#lib/ts/import";

  interface Props {
    onimport: (source: string, language: DocumentLanguage) => Promise<void>;
    onclose: () => void;
  }

  let { onimport, onclose }: Props = $props();

  let source = $state<string | null>(null);
  let language = $state<DocumentLanguage>("typst");
  let busy = $state(false);

  const fileName = $derived(source?.split(/[\\/]/).pop() ?? "");
  const isNotion = $derived(fileName.toLowerCase().endsWith(".zip"));

  async function choose() {
    const [picked] = await pickFiles("documents");
    if (picked) source = picked;
  }

  async function submit() {
    if (!source) return;
    busy = true;
    await onimport(source, isNotion ? "typst" : language);
    busy = false;
  }
</script>

<Modal title="Import a document" icon="mdi:file-import-outline" {onclose}>
  <div class="flex flex-col gap-3 text-sm">
    <p class="text-xs text-[var(--color-ink-muted)]">
      A Word file (.docx) becomes a project with its pictures. For Google Docs, choose File, Download, Microsoft Word first. A Notion export (.zip, exported as Markdown and CSV) becomes a project with a Typst file for each page.
    </p>
    <button class="btn btn-secondary self-start" onclick={choose}>
      <Icon icon="mdi:file-upload-outline" />
      {source ? "Choose another file" : "Choose a file"}
    </button>
    {#if source}
      <p class="truncate text-xs"><span class="text-[var(--color-ink-muted)]">Selected:</span> {fileName}</p>
    {/if}
    {#if source && !isNotion}
      <LanguagePicker bind:language />
    {/if}
  </div>

  {#snippet footer()}
    <button class="btn btn-ghost" onclick={onclose}>Cancel</button>
    <button class="btn btn-primary" disabled={!source || busy} onclick={submit}>
      {#if busy}<Icon icon="mdi:loading" class="animate-spin" />{/if}
      {busy ? "Importing..." : "Import"}
    </button>
  {/snippet}
</Modal>
