<script lang="ts">
  import Icon from "@iconify/svelte";
  import { onMount, untrack } from "svelte";
  import Modal from "../Modal.svelte";
  import TemplateDetails from "./TemplateDetails.svelte";
  import { fetchTemplateLayout, templateTitle, type CreatedKind, type TemplateAuthor, type TemplateLayout, type UniverseTemplate } from "#lib/ts/templates";

  let {
    template,
    oncreate,
    onclose,
  }: {
    template: UniverseTemplate;
    oncreate: (template: UniverseTemplate, title: string, authors: TemplateAuthor[], kind?: CreatedKind) => Promise<void>;
    onclose: () => void;
  } = $props();

  let title = $state(untrack(() => templateTitle(template)));
  let authors = $state<TemplateAuthor[]>([]);
  let layout = $state<TemplateLayout | null>(null);
  let kind = $state<CreatedKind | undefined>(undefined);

  onMount(async () => {
    layout = await fetchTemplateLayout(template).catch(() => null);
    kind = layout?.default_kind;
  });
  let creating = $state(false);
  let problem = $state("");

  async function create() {
    if (!title.trim() || creating) return;
    creating = true;
    problem = "";
    try {
      await oncreate(template, title.trim(), authors.filter((author) => author.name.trim()), kind);
    } catch (error) {
      problem = String(error);
      creating = false;
    }
  }
</script>

<Modal title={templateTitle(template)} icon="ph:squares-four" width="max-w-2xl" {onclose}>
  <TemplateDetails {template} {layout} bind:title bind:authors bind:kind oncreate={create} />

  {#snippet footer()}
    {#if problem}
      <p class="mr-auto text-xs text-[var(--color-danger)]">{problem}</p>
    {/if}
    <button class="btn btn-ghost" onclick={onclose} disabled={creating}>Cancel</button>
    <button type="submit" form="template-create-form" class="btn btn-primary" disabled={!title.trim() || creating}>
      {#if creating}<Icon icon="ph:spinner" class="animate-spin" />{/if}
      {creating ? "Creating..." : "Create"}
    </button>
  {/snippet}
</Modal>
