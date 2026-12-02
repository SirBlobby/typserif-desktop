import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { editorTabs } from "#lib/ts/editor/tabs.svelte";
import { guard } from "#lib/ts/page/dialogs.svelte";
import { fileSelection } from "#lib/ts/page/file-selection.svelte";
import {
  app,
  compile,
  openFile,
  refreshEntries,
  refreshTarget,
  setError,
  setStatus,
} from "#lib/ts/state.svelte";
import * as api from "#lib/ts/api";
import { pickFiles } from "#lib/ts/import";

function joinInTarget(parent: string, name: string): string {
  return parent ? `${parent}/${name}` : name;
}

function targetChild(relative: string): string {
  return `${app.target?.path}/${relative}`;
}

export async function importFiles(folder?: string) {
  const sources = await pickFiles("all");
  if (sources.length === 0) return;

  try {
    if (app.view === "editor" && app.target) {
      const destination = folder ?? fileSelection.folder;
      const imported = await api.importIntoFolder(
        destination ? targetChild(destination) : app.target.path,
        sources,
      );
      await refreshTarget();
      await compile();
      setStatus(`Imported ${imported.length} file(s)`);
    } else {
      const imported = await api.importIntoFolder(app.currentDir, sources);
      await refreshEntries();
      setStatus(`Imported ${imported.length} file(s)`);
    }
  } catch (error) {
    setError(error);
  }
}

const FOLDER_PLACEHOLDER = ".keep";

export const createFileInTarget = (path: string) =>
  guard(async () => {
    await api.writeTargetFile(app.target!.path, path, "");
    await refreshTarget();
    await openFile(path);
  });

export const createFolderInTarget = (parent: string, name: string) =>
  guard(async () => {
    const folder = joinInTarget(parent, name.trim().replace(/^\/+|\/+$/g, ""));
    if (app.target!.cloud_project_id) {
      await api.writeTargetFile(app.target!.path, `${folder}/${FOLDER_PLACEHOLDER}`, "");
    } else {
      await api.createFolderEntry(app.target!.path, folder);
    }
    await refreshTarget();
  });

function isWithin(path: string, entry: string): boolean {
  return path === entry || path.startsWith(`${entry}/`);
}

function movedPath(path: string, from: string, to: string): string | null {
  if (!isWithin(path, from)) return null;
  return path === from ? to : `${to}/${path.slice(from.length + 1)}`;
}

async function relocateInTarget(from: string, to: string) {
  await api.renameTargetEntry(app.target!.path, from, to);
  editorTabs.rename((path) => movedPath(path, from, to));
  await refreshTarget();
  const activeMoved = app.activePath ? movedPath(app.activePath, from, to) : null;
  if (activeMoved) await openFile(activeMoved);
  await compile();
}

export const moveInTarget = (path: string, destination: string) =>
  guard(async () => {
    const name = path.split("/").pop() ?? path;
    await relocateInTarget(path, joinInTarget(destination, name));
  });

export const duplicateInTarget = (path: string) =>
  guard(async () => {
    await api.duplicateEntry(targetChild(path));
    await refreshTarget();
  });

export async function revealInTarget(path: string) {
  try {
    const absolute = await api.absolutePath(targetChild(path));
    await revealItemInDir(absolute);
  } catch (error) {
    setError(error);
  }
}

export const renameFile = (path: string, next: string) =>
  guard(async () => {
    await relocateInTarget(path, next);
  });

export const deleteFile = (paths: string[]) =>
  guard(async () => {
    await api.deleteTargetEntries(app.target!.path, paths);
    const activePath = app.activePath;
    if (activePath && paths.some((path) => isWithin(activePath, path))) {
      app.activePath = null;
      app.editorContent = "";
    }
    fileSelection.entries = new Set();
    fileSelection.primary = null;
    await refreshTarget();
    await compile();
  });

export async function setEntrypoint(path: string) {
  if (!app.target) return;
  try {
    await api.setTargetEntrypoint(app.target.path, path);
    await refreshTarget();
    await compile();
    setStatus(`'${path}' is now the entrypoint`);
  } catch (error) {
    setError(error);
  }
}
