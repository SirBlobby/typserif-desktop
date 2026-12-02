<script lang="ts">
  import type { EditorView } from "@codemirror/view";
  import AssetsModal from "#lib/components/AssetsModal.svelte";
  import ConfirmModal from "#lib/components/ConfirmModal.svelte";
  import NewFileModal from "#lib/components/NewFileModal.svelte";
  import PageSettingsModal from "#lib/components/PageSettingsModal.svelte";
  import PromptModal from "#lib/components/PromptModal.svelte";
  import CitationsModal from "#lib/components/citations/CitationsModal.svelte";
  import { close, dialogs } from "#lib/ts/page/dialogs.svelte";
  import { app, compile, refreshTarget } from "#lib/ts/state.svelte";
  import { isLatexPath } from "#lib/ts/document-language";
  import { insertText } from "#lib/ts/editor-actions";
  import {
    createFileInTarget,
    createFolderInTarget,
    deleteFile,
    renameFile,
  } from "#lib/ts/page/target-actions";

  let { view }: { view: EditorView | null } = $props();

  const dialog = $derived(dialogs.current);
  const targetFolders = $derived(
    (app.target?.files ?? []).filter((file) => file.is_dir).map((file) => file.path),
  );
  const newFileExtension = $derived(
    app.target?.entrypoint.toLowerCase().endsWith(".tex") ? "tex" : "typ",
  );
</script>

{#if dialog.kind === "new-file"}
  {@const target = dialog}
  <NewFileModal
    existingPaths={(app.target?.files ?? []).map((file) => file.path)}
    folders={targetFolders}
    initialFolder={targetFolders.includes(target.parent) ? target.parent : ""}
    defaultExtension={newFileExtension}
    onsubmit={createFileInTarget}
    onclose={close}
  />
{:else if dialog.kind === "new-subfolder"}
  {@const target = dialog}
  <PromptModal
    title={target.parent ? `New folder in ${target.parent}` : "New folder"}
    label="Folder name"
    icon="ph:folder-plus"
    placeholder="figures"
    onsubmit={(name) => createFolderInTarget(target.parent, name)}
    onclose={close}
  />
{:else if dialog.kind === "rename-file"}
  {@const target = dialog}
  <PromptModal
    title={targetFolders.includes(target.path) ? "Rename folder" : "Rename file"}
    label="New path"
    value={target.path}
    confirmLabel="Rename"
    onsubmit={(next) => renameFile(target.path, next)}
    onclose={close}
  />
{:else if dialog.kind === "delete-file"}
  {@const target = dialog}
  <ConfirmModal
    title={target.paths.length > 1 ? "Delete files" : "Delete file"}
    message={target.paths.length > 1
      ? `${target.paths.length} items will be permanently deleted.`
      : `'${target.paths[0]}' will be permanently deleted.`}
    onconfirm={() => deleteFile(target.paths)}
    onclose={close}
  />
{:else if dialog.kind === "assets"}
  <AssetsModal
    oninsert={app.view === "editor" && view
      ? (snippet) => {
          insertText(view, snippet);
          close();
        }
      : undefined}
    onchanged={compile}
    onclose={close}
  />
{:else if dialog.kind === "citations" && app.target}
  <CitationsModal
    path={app.target.path}
    latex={isLatexPath(app.activePath ?? "")}
    view={view}
    onchanged={async () => {
      await refreshTarget();
      await compile();
    }}
    onopensettings={() => (dialogs.current = { kind: "settings", section: "citations" })}
    onclose={close}
  />
{:else if dialog.kind === "page-settings"}
  <PageSettingsModal view={view} onclose={close} />
{/if}
