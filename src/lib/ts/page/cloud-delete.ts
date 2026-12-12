import * as api from "#lib/ts/api";
import { app, refreshCloud, setError } from "#lib/ts/state.svelte";
import { showToast } from "#lib/ts/toasts.svelte";
import { dialogs, type Dialog } from "./dialogs.svelte";

export type DeletableKind = "document" | "project" | "folder" | "file";

const retentionBySpace = new Map<string, number>();

function spaceKey() {
  return app.cloudSpace ?? "personal";
}

async function trashKeepsItems() {
  const key = spaceKey();
  if (!retentionBySpace.has(key)) {
    const days = await api.cloudTrash().then((listing) => listing.retention_days, () => 0);
    retentionBySpace.set(key, days);
  }
  return retentionBySpace.get(key) !== 0;
}

function itemName(kind: DeletableKind, id: string) {
  if (kind === "project") return app.cloudProjects.find((project) => project.id === id)?.name;
  if (kind === "folder") return app.cloudFolders.find((folder) => folder.id === id)?.name;
  if (kind === "file") return app.cloudFiles.find((file) => file.id === id)?.name;
  return [...app.cloudDocuments, ...app.cloudDrawings].find((document) => document.id === id)?.title;
}

function deleteNow(kind: DeletableKind, id: string) {
  if (kind === "project") return api.cloudDeleteProject(id);
  if (kind === "folder") return api.cloudDeleteFolder(id);
  if (kind === "file") return api.cloudDeleteFile(id);
  return api.cloudDeleteDocument(id);
}

async function restore(kind: DeletableKind, id: string) {
  const listing = await api.cloudTrash();
  const entry = listing.items.find((item) => item.kind === kind && item.item_id === id);
  if (!entry) throw new Error("It is no longer in the trash.");
  await api.cloudRestoreTrashEntry(entry.id);
  await refreshCloud();
}

export async function requestCloudDelete(kind: DeletableKind, id: string, confirmDialog: Dialog) {
  if (!(await trashKeepsItems())) {
    dialogs.current = confirmDialog;
    return;
  }
  const name = itemName(kind, id) ?? "The item";
  try {
    await deleteNow(kind, id);
    await refreshCloud();
    showToast({ message: `'${name}' moved to the trash`, actionLabel: "Undo", action: () => restore(kind, id) });
  } catch (error) {
    setError(error);
  }
}
