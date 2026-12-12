import { close, dialogs, guard } from "#lib/ts/page/dialogs.svelte";
import {
  app,
  browseTo,
  downloadCloudFile,
  openFile,
  refreshCloud,
  refreshEntries,
  refreshTarget,
  setError,
  setStatus,
} from "#lib/ts/state.svelte";
import * as api from "#lib/ts/api";
import type { BrowseEntry, CloudFile, CloudFolder } from "#lib/ts/api";
import { pickFiles } from "#lib/ts/import";
import { publishServerPackage } from "#lib/ts/server-packages";

export async function publishCloudProject(projectId: string) {
  close();
  try {
    const pack = await publishServerPackage(projectId);
    setStatus(`Published @${pack.namespace}/${pack.name}:${pack.latest_version}`);
  } catch (error) {
    setError(error);
  }
}

export const currentCloudFolder = () =>
  app.cloudFolder === "shared" ? null : app.cloudFolder;

export const linkEntry = (entry: BrowseEntry) =>
  guard(async () => {
    const report = await api.cloudLinkProject(entry.path);
    await refreshEntries();
    await refreshCloud();
    setStatus(`Uploaded ${report.pushed.length} files to a new cloud project`);
  });

export const saveDocumentToCloud = (entry: BrowseEntry, title: string) =>
  guard(async () => {
    await api.cloudCreateDocument(entry.path, title);
    await refreshEntries();
    setStatus(`Saved '${entry.name}' to the cloud`);
  });

export const createCloudProject = (name: string) =>
  guard(async () => {
    await api.cloudCreateProject(name, currentCloudFolder(), dialogs.createLanguage);
    await refreshCloud();
  });

export const createCloudDocument = (title: string) =>
  guard(async () => {
    await api.cloudNewDocument(title, currentCloudFolder(), dialogs.createLanguage);
    await refreshCloud();
  });

export const createCloudFolder = (name: string) =>
  guard(async () => {
    await api.cloudCreateFolder(name, currentCloudFolder());
    await refreshCloud();
  });

export const renameCloudFolder = (folder: CloudFolder, name: string) =>
  guard(async () => {
    await api.cloudRenameFolder(folder.id, name);
    await refreshCloud();
  });

export const deleteCloudFolder = (folder: CloudFolder) =>
  guard(async () => {
    await api.cloudDeleteFolder(folder.id);
    await refreshCloud();
  });

export const deleteCloudProject = (id: string) =>
  guard(async () => {
    await api.cloudDeleteProject(id);
    await refreshCloud();
  });

export const deleteCloudDocument = (id: string) =>
  guard(async () => {
    await api.cloudDeleteDocument(id);
    await refreshCloud();
  });

export const deleteCloudFile = (id: string) =>
  guard(async () => {
    await api.cloudDeleteFile(id);
    await refreshCloud();
  });

export const uploadCloudFiles = () =>
  guard(async () => {
    const sources = await pickFiles("assets");
    if (sources.length === 0) return;

    const folderId = currentCloudFolder();
    for (const source of sources) {
      await api.cloudUploadFile(source, folderId);
    }
    await refreshCloud();
    setStatus(`Uploaded ${sources.length} file(s) to Typserif`);
  });

export const renameCloudFile = (file: CloudFile, name: string) =>
  guard(async () => {
    await api.cloudRenameFile(file.id, name);
    await refreshCloud();
  });

export async function openCloudFile(fileId: string, name: string) {
  const path = await downloadCloudFile(fileId, name);
  if (!path) return;
  if (api.isViewablePath(name)) {
    dialogs.viewer = { paths: [path], index: 0 };
  } else {
    setStatus(`'${name}' is in your shared assets. Insert it from the Assets panel in the editor`);
  }
}

export const cloneCloudProject = (id: string, name: string) =>
  guard(async () => {
    const parent = app.currentDir;
    await api.cloudCloneProject(id, name, parent);
    app.scope = "local";
    await browseTo(parent);
    setStatus(`Downloaded '${name}' to this device`);
  });

export const resolveDocumentConflicts = (resolutions: api.Resolution[]) =>
  guard(async () => {
    for (const resolution of resolutions) {
      await api.cloudResolveDocument(
        app.target!.path,
        resolution.content,
        resolution.server_hash,
      );
    }
    app.conflicts = [];
    if (app.activePath) await openFile(app.activePath);
    setStatus("Conflicts resolved and uploaded");
  });

export const resolveConflicts = (resolutions: api.Resolution[]) =>
  guard(async () => {
    const report = await api.cloudResolveConflicts(
      app.target!.path,
      resolutions,
    );
    app.conflicts = report.conflicts;
    await refreshTarget();
    if (app.activePath) await openFile(app.activePath);
    setStatus("Conflicts resolved and uploaded");
  });
