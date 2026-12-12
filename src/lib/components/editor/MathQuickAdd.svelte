<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { EditorView } from "@codemirror/view";
  import { clampMenu } from "#lib/ts/menu-position";
  import { insertMathTemplate, mathTemplates, type MathTemplate, type QuickAddLanguage } from "#lib/ts/editor/quick-add/math-templates";
  import { blocksFor, insertSizedBlock, type SizedBlock } from "#lib/ts/editor/quick-add/sized-blocks";

  interface Props {
    view: EditorView | null;
    language: QuickAddLanguage;
    disabled?: boolean;
  }

  let { view, language, disabled = false }: Props = $props();

  let position = $state<{ top: number; left: number } | null>(null);
  let chosenId = $state("matrix");
  let rows = $state(2);
  let columns = $state(2);

  const sizedBlocks = $derived(blocksFor(language).filter((block) => block.inMathPanel));
  const chosen = $derived(sizedBlocks.find((block) => block.id === chosenId) ?? sizedBlocks[0]);

  function toggle(event: MouseEvent) {
    event.stopPropagation();
    if (position) {
      position = null;
      return;
    }
    const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
    position = { top: bounds.bottom + 4, left: bounds.left };
  }

  function choose(block: SizedBlock) {
    chosenId = block.id;
    rows = block.defaultSize.rows;
    columns = block.defaultSize.columns;
  }

  function insertTemplate(template: MathTemplate) {
    position = null;
    if (view) insertMathTemplate(view, template, language);
  }

  function insertSized(event: SubmitEvent) {
    event.preventDefault();
    position = null;
    if (view && chosen) insertSizedBlock(view, chosen, { rows, columns }, language);
  }

  function sizeLabel(block: SizedBlock) {
    if (block.twoDimensional) return "Rows";
    if (block.id === "aligned") return "Lines";
    return block.id === "cases" ? "Cases" : "Entries";
  }
</script>

<svelte:window onclick={() => (position = null)} onkeydown={(event) => event.key === "Escape" && (position = null)} />

<button
  class="icon-btn w-auto gap-0.5 px-1.5 {position ? 'icon-btn-active' : ''}"
  title="Math quick add"
  aria-label="Math quick add"
  aria-haspopup="menu"
  aria-expanded={!!position}
  {disabled}
  onclick={toggle}
>
  <Icon icon="mdi:function-variant" class="text-base" />
  <Icon icon="ph:caret-down" class="text-[10px]" />
</button>

{#if position}
  <div
    use:clampMenu
    role="menu"
    tabindex="-1"
    class="menu fixed z-50 w-80 p-2"
    style="top: {position.top}px; left: {position.left}px;"
    onclick={(event) => event.stopPropagation()}
    onkeydown={(event) => event.stopPropagation()}
  >
    <p class="px-1 pb-1 text-[11px] font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">Math</p>
    <div class="grid grid-cols-5 gap-1">
      {#each mathTemplates as template (template.id)}
        <button
          role="menuitem"
          title={template.label}
          aria-label={template.label}
          class="flex h-10 items-center justify-center rounded-md border border-[var(--color-line)] font-serif text-sm hover:border-[var(--color-accent)] hover:bg-[var(--color-accent-soft)]"
          onclick={() => insertTemplate(template)}
        >
          {template.preview}
        </button>
      {/each}
    </div>

    <form onsubmit={insertSized} class="mt-2 border-t border-[var(--color-line)] pt-2">
      <p class="px-1 pb-1 text-[11px] font-semibold uppercase tracking-wide text-[var(--color-ink-muted)]">With a size</p>
      <div class="flex flex-wrap gap-1">
        {#each sizedBlocks as block (block.id)}
          <button
            type="button"
            class="flex items-center gap-1 rounded-md px-2 py-1 text-xs {chosen?.id === block.id ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : 'hover:bg-[var(--color-surface-sunken)]'}"
            onclick={() => choose(block)}
          >
            <Icon icon={block.icon} class="text-sm" />
            {block.label}
          </button>
        {/each}
      </div>
      {#if chosen}
        <div class="mt-2 flex items-end gap-2">
          <label class="flex flex-col gap-0.5 text-[11px] text-[var(--color-ink-muted)]">
            {sizeLabel(chosen)}
            <input type="number" min="1" max={chosen.maxRows} bind:value={rows} class="field field-sm w-16" />
          </label>
          {#if chosen.twoDimensional}
            <span class="pb-1.5 text-sm text-[var(--color-ink-muted)]">×</span>
            <label class="flex flex-col gap-0.5 text-[11px] text-[var(--color-ink-muted)]">
              Columns
              <input type="number" min="1" max={chosen.maxColumns} bind:value={columns} class="field field-sm w-16" />
            </label>
          {/if}
          <button type="submit" class="btn btn-primary ml-auto">Insert</button>
        </div>
      {/if}
      <p class="mt-2 px-1 text-[11px] text-[var(--color-ink-muted)]">Tip: type <code>/matrix 3x3</code> or <code>/table 4x5</code> in the editor.</p>
    </form>
  </div>
{/if}
