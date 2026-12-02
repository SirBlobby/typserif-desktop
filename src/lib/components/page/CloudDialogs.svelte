<script lang="ts">
  import ConfirmModal from "#lib/components/ConfirmModal.svelte";
  import LanguagePicker from "#lib/components/LanguagePicker.svelte";
  import PromptModal from "#lib/components/PromptModal.svelte";
  import { close, dialogs } from "#lib/ts/page/dialogs.svelte";
  import { languageLabel } from "#lib/ts/document-language";
  import {
    cloneCloudProject,
    createCloudDocument,
    createCloudFolder,
    createCloudProject,
    deleteCloudDocument,
    deleteCloudFile,
    deleteCloudFolder,
    deleteCloudProject,
    publishCloudProject,
    renameCloudFile,
    renameCloudFolder,
  } from "#lib/ts/page/cloud-actions";

  const dialog = $derived(dialogs.current);
</script>

{#if dialog.kind === "new-cloud-project"}
  <PromptModal
    title="New {languageLabel(dialogs.createLanguage)} cloud project"
    label="Project name"
    icon="ph:cloud-plus"
    onsubmit={createCloudProject}
    onclose={close}
  >
    <LanguagePicker bind:language={dialogs.createLanguage} />
  </PromptModal>
{:else if dialog.kind === "new-cloud-document"}
  <PromptModal
    title="New {languageLabel(dialogs.createLanguage)} cloud document"
    label="Document title"
    icon="ph:cloud-plus"
    onsubmit={createCloudDocument}
    onclose={close}
  >
    <LanguagePicker bind:language={dialogs.createLanguage} />
  </PromptModal>
{:else if dialog.kind === "new-cloud-folder"}
  <PromptModal
    title="New cloud folder"
    label="Folder name"
    icon="ph:folder-plus"
    onsubmit={createCloudFolder}
    onclose={close}
  />
{:else if dialog.kind === "rename-cloud-folder"}
  {@const target = dialog}
  <PromptModal
    title="Rename folder"
    label="New name"
    value={target.folder.name}
    confirmLabel="Rename"
    onsubmit={(name) => renameCloudFolder(target.folder, name)}
    onclose={close}
  />
{:else if dialog.kind === "delete-cloud-folder"}
  {@const target = dialog}
  <ConfirmModal
    title="Delete cloud folder"
    message="'{target.folder.name}' will be permanently removed from Typserif. It must be empty first."
    onconfirm={() => deleteCloudFolder(target.folder)}
    onclose={close}
  />
{:else if dialog.kind === "delete-cloud-project"}
  {@const target = dialog}
  <ConfirmModal
    title="Delete cloud project"
    message="This permanently deletes the project and its files from Typserif. Local copies are kept."
    onconfirm={() => deleteCloudProject(target.id)}
    onclose={close}
  />
{:else if dialog.kind === "publish-cloud-project"}
  {@const target = dialog}
  <ConfirmModal
    title="Publish as package"
    message={`Publish '${target.name}' with the name and version in its typst.toml? A new package is private. A published version cannot be changed.`}
    confirmLabel="Publish"
    onconfirm={() => publishCloudProject(target.id)}
    onclose={close}
  />
{:else if dialog.kind === "delete-cloud-document"}
  {@const target = dialog}
  <ConfirmModal
    title="Delete cloud document"
    message="This permanently deletes the document from Typserif. A local copy, if downloaded, is kept."
    onconfirm={() => deleteCloudDocument(target.id)}
    onclose={close}
  />
{:else if dialog.kind === "delete-cloud-file"}
  {@const target = dialog}
  <ConfirmModal
    title="Delete cloud file"
    message="This permanently deletes the file from Typserif."
    onconfirm={() => deleteCloudFile(target.id)}
    onclose={close}
  />
{:else if dialog.kind === "rename-cloud-file"}
  {@const target = dialog}
  <PromptModal
    title="Rename file"
    label="New name"
    value={target.file.name}
    confirmLabel="Rename"
    onsubmit={(name) => renameCloudFile(target.file, name)}
    onclose={close}
  />
{:else if dialog.kind === "clone-cloud-project"}
  {@const target = dialog}
  <PromptModal
    title="Download project"
    label="Save as project"
    icon="ph:download-simple"
    value={target.name}
    confirmLabel="Download"
    onsubmit={(name) => cloneCloudProject(target.id, name)}
    onclose={close}
  />
{/if}
