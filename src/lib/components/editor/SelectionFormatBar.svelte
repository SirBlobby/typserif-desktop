<script lang="ts">
  import { tick } from 'svelte';
  import Icon from '@iconify/svelte';
  import type { EditorView } from '@codemirror/view';
  import { commentMarkerFor } from '#lib/ts/editor/file-kind';
  import { openSelectionSession, slashSessionStore, type SlashConfig } from '#lib/ts/editor/slash/slash-session';
  import { typstSlashCommands } from '#lib/ts/editor/slash/typst-slash-commands';
  import type { SelectionBox } from '#lib/ts/api';

  let { selection, view, oncomment }: { selection: SelectionBox[]; view: EditorView | null; oncomment: (() => void) | null } = $props();

  const BAR_HEIGHT = 40;
  const EDGE_GAP = 8;
  const commandIds = ['bold', 'italic', 'underline', 'strike', 'highlight', 'inline-code', 'link', 'heading-1', 'heading-2', 'normal-text'];
  const commands = typstSlashCommands.filter((command) => commandIds.includes(command.id));

  let barWidth = $state(0);
  let pressingPage = $state(false);
  let position = $state<{ left: number; top: number } | null>(null);
  let config = $derived<SlashConfig>({
    fileKind: 'typst',
    context: { commentMarker: commentMarkerFor('typst') }
  });
  let visible = $derived(selection.length > 0 && !pressingPage && !$slashSessionStore && position !== null);

  function updatePosition() {
    const boxes = document.querySelectorAll('.typing-selection');
    const workArea = boxes[0]?.closest('[data-preview-viewport]')?.getBoundingClientRect();
    if (boxes.length === 0 || !workArea) {
      position = null;
      return;
    }
    const first = boxes[0].getBoundingClientRect();
    if (first.bottom < workArea.top || first.top > workArea.bottom) {
      position = null;
      return;
    }
    const above = first.top - BAR_HEIGHT - EDGE_GAP;
    const top = above >= workArea.top ? above : first.bottom + EDGE_GAP;
    const left = Math.max(EDGE_GAP, Math.min(first.left, window.innerWidth - barWidth - EDGE_GAP));
    position = { left, top };
  }

  $effect(() => {
    void selection;
    void barWidth;
    tick().then(updatePosition);
  });

  function keepEditorFocus(event: MouseEvent) {
    event.preventDefault();
  }

  function handleMousedown(event: MouseEvent) {
    pressingPage = (event.target as Element).closest('[data-page]') !== null;
  }

  function showMore() {
    if (view) openSelectionSession(view, config);
  }
</script>

<svelte:window onmousedown={handleMousedown} onmouseup={() => (pressingPage = false)} onresize={updatePosition} onscrollcapture={updatePosition} />

{#if visible && position}
  <div
    bind:offsetWidth={barWidth}
    role="toolbar"
    aria-label="Format selection"
    tabindex="-1"
    onmousedown={keepEditorFocus}
    class="fixed z-[55] flex h-10 items-center gap-0.5 rounded-lg border border-[var(--color-line)] bg-[var(--color-surface-raised)] px-1 text-[var(--color-ink)] shadow-xl"
    style="left: {position.left}px; top: {position.top}px;"
  >
    {#each commands as command (command.id)}
      <button
        type="button"
        title={command.label}
        aria-label={command.label}
        onclick={() => view && command.run(view, config.context)}
        class="rounded p-1.5 hover:bg-[var(--color-line)]"
      >
        <Icon icon={command.icon} class="text-lg" />
      </button>
    {/each}
    {#if oncomment}
      <button type="button" title="Comment" aria-label="Comment" onclick={oncomment} class="rounded p-1.5 hover:bg-[var(--color-line)]">
        <Icon icon="mdi:comment-plus-outline" class="text-lg" />
      </button>
    {/if}
    <button type="button" title="More commands (/)" aria-label="More commands" onclick={showMore} class="rounded p-1.5 hover:bg-[var(--color-line)]">
      <Icon icon="mdi:dots-horizontal" class="text-lg" />
    </button>
  </div>
{/if}
