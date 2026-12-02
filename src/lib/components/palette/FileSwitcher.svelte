<script lang="ts">
  import { tick } from "svelte";
  import Icon from "@iconify/svelte";
  import type { EditorView } from "@codemirror/view";
  import type { FileEntry } from "#lib/ts/api";
  import { paletteItems } from "#lib/ts/editor/palette-items";
  import type { SlashConfig } from "#lib/ts/editor/slash/slash-session";
  import PaletteShell from "./PaletteShell.svelte";

  interface Props {
    files: FileEntry[];
    openTabs: string[];
    commands: SlashConfig | null;
    view: EditorView | null;
    onopen: (path: string) => void;
    onclose: () => void;
  }

  let { files, openTabs, commands, view, onopen, onclose }: Props = $props();

  let query = $state("");
  let selectedIndex = $state(0);
  let items = $derived(paletteItems(files, openTabs, commands, query));

  $effect(() => {
    void query;
    selectedIndex = 0;
  });

  async function choose(index: number) {
    const item = items[index];
    if (!item) return;
    onclose();
    if (item.kind === "file") {
      onopen(item.id);
      return;
    }
    if (!view || !commands) return;
    await tick();
    view.focus();
    item.command.run(view, commands.context);
  }
</script>

<PaletteShell
  label="Go to file"
  icon="ph:magnifying-glass"
  placeholder="Go to file, or type / for commands"
  bind:query
  bind:selectedIndex
  resultCount={items.length}
  hint="Arrow keys to choose, Enter to open, Esc to close"
  onchoose={choose}
  {onclose}
>
  {#each items as item, index (item.kind + item.id)}
    <button
      role="option"
      aria-selected={index === selectedIndex}
      onmousemove={() => (selectedIndex = index)}
      onclick={() => choose(index)}
      class="flex w-full items-center gap-2 px-3 py-1.5 text-left text-[13px] {index === selectedIndex ? 'bg-[var(--color-accent-soft)] text-[var(--color-accent)]' : ''}"
    >
      <Icon icon={item.kind === "command" ? item.command.icon : "ph:file-text"} class="shrink-0 text-sm text-[var(--color-ink-muted)]" />
      <span class="truncate">{item.kind === "command" ? item.command.label : item.id}</span>
      {#if item.kind === "command"}
        <span class="min-w-0 flex-1 truncate text-xs text-[var(--color-ink-muted)]">{item.command.description}</span>
      {/if}
    </button>
  {:else}
    <p class="px-3 py-3 text-center text-sm text-[var(--color-ink-muted)]">No results.</p>
  {/each}
</PaletteShell>
