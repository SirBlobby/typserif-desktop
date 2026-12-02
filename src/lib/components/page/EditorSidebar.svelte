<script lang="ts">
  import type { EditorView } from "@codemirror/view";
  import Icon from "@iconify/svelte";
  import FileTree from "#lib/components/FileTree.svelte";
  import OutlinePanel from "#lib/components/editor/OutlinePanel.svelte";
  import { dialogs } from "#lib/ts/page/dialogs.svelte";
  import { fileSelection } from "#lib/ts/page/file-selection.svelte";
  import { app, openFile } from "#lib/ts/state.svelte";
  import { revealOffset } from "#lib/ts/editor-preview-sync";
  import {
    duplicateInTarget,
    importFiles,
    moveInTarget,
    revealInTarget,
    setEntrypoint,
  } from "#lib/ts/page/target-actions";

  interface Props {
    view: EditorView | null;
    collapsed: boolean;
    ontoggle: () => void;
  }

  let { view, collapsed, ontoggle }: Props = $props();
</script>

{#if !app.target?.standalone && collapsed}
  <div
    class="flex w-10 shrink-0 flex-col items-center border-r border-[var(--color-line)] bg-[var(--color-surface)] py-1.5"
  >
    <button
      class="icon-btn"
      title="Show files"
      aria-label="Show files"
      onclick={ontoggle}
    >
      <Icon icon="ph:sidebar-simple" class="text-base" />
    </button>
  </div>
{:else if !app.target?.standalone}
  <div
    class="flex w-60 shrink-0 flex-col border-r border-[var(--color-line)] bg-[var(--color-surface)]"
  >
    <div class="bar justify-between pl-3 pr-1.5">
      <span class="section-label truncate">
        {fileSelection.folder ? fileSelection.folder : "Files"}
      </span>
      <button
        class="icon-btn"
        title="Hide files"
        aria-label="Hide files"
        onclick={ontoggle}
      >
        <Icon icon="ph:sidebar-simple" class="text-sm" />
      </button>
    </div>

    <FileTree
      files={app.target?.files ?? []}
      activePath={app.activePath}
      entrypoint={app.target?.entrypoint ?? "main.typ"}
      selected={fileSelection.entries}
      dropTarget={fileSelection.dropTarget}
      onopen={openFile}
      onselect={(paths, primary, isDir) => {
        fileSelection.entries = new Set(paths);
        fileSelection.primary = primary;
        fileSelection.isDir = isDir;
      }}
      onrename={(path) => (dialogs.current = { kind: "rename-file", path })}
      ondelete={(paths) => (dialogs.current = { kind: "delete-file", paths })}
      onduplicate={duplicateInTarget}
      onreveal={revealInTarget}
      onsetentry={setEntrypoint}
      onmove={moveInTarget}
      onnewfile={(parent) => (dialogs.current = { kind: "new-file", parent })}
      onnewfolder={(parent) => (dialogs.current = { kind: "new-subfolder", parent })}
      onimport={(parent) => importFiles(parent)}
    />
    {#if app.activePath && /\.(typ|tex|md|markdown)$/i.test(app.activePath)}
      <OutlinePanel content={app.editorContent} filePath={app.activePath} onjump={(offset) => view && revealOffset(view, offset)} />
    {/if}
  </div>
{/if}
