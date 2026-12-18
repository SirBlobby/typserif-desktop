import { library } from "#lib/ts/library.svelte";
import { close, dialogs, guard } from "#lib/ts/page/dialogs.svelte";
import {
  app,
  openTarget,
  refreshEntries,
  refreshTarget,
  saveActiveFile,
  setError,
  setStatus,
} from "#lib/ts/state.svelte";
import * as api from "#lib/ts/api";
import type { BrowseEntry } from "#lib/ts/api";
import { pickFiles } from "#lib/ts/import";
import type { DocumentLanguage } from "#lib/ts/document-language";
import { createFromTemplate, type CreatedKind, type TemplateAuthor, type UniverseTemplate } from "#lib/ts/templates";

export const createProject = (name: string) =>
  guard(async () => {
    const path = await api.createProjectEntry(app.currentDir, name, dialogs.createLanguage);
    await refreshEntries();
    await openTarget(path);
  });

export async function createTemplateEntry(template: UniverseTemplate, title: string, authors: TemplateAuthor[], kind?: CreatedKind) {
  const created = await createFromTemplate(template, title, app.currentDir, authors, kind);
  app.scope = "local";
  await refreshEntries();
  await openTarget(created.path);
  if (created.authors_filled === false) {
    setStatus("This template has no author field to fill in, so add the authors in the document yourself.");
  }
}

export async function openGit() {
  if (!app.target) return;
  if (app.dirty) await saveActiveFile();
  dialogs.current = { kind: "git", path: app.target.path };
}

export async function gitChanged(path: string) {
  if (app.view === "editor" && app.target?.path === path) await refreshTarget();
  else await refreshEntries();
}

export async function openImportedProject(path: string) {
  close();
  await refreshEntries();
  await openTarget(path);
}

export const createFolder = (name: string) =>
  guard(async () => {
    await api.createFolderEntry(app.currentDir, name);
    await refreshEntries();
  });

export const createDocument = (name: string) =>
  guard(async () => {
    const path = await api.createDocumentEntry(app.currentDir, name, dialogs.createLanguage);
    await refreshEntries();
    await openTarget(path);
  });

export const renameEntry = (entry: BrowseEntry, name: string) =>
  guard(async () => {
    library.moved(entry.path, await api.renameEntry(entry.path, name));
    await refreshEntries();
  });

export const deleteEntry = (entry: BrowseEntry) =>
  guard(async () => {
    await api.deleteEntry(entry.path);
    library.removed(entry.path);
    await refreshEntries();
    setStatus(`Deleted '${entry.name}'`);
  });

export async function importZip() {
  const [source] = await pickFiles("archives");
  if (!source) return;

  try {
    setStatus("Importing the archive...");
    const path = await api.importZipProject(app.currentDir, source);
    await refreshEntries();
    await openTarget(path);
    setStatus(`Imported '${path.split("/").pop()}'`);
  } catch (error) {
    setError(error);
  }
}

export const importDocument = (source: string, language: DocumentLanguage) =>
  guard(async () => {
    setStatus("Converting with pandoc...");
    const path = await api.importDocumentProject(app.currentDir, source, language);
    await refreshEntries();
    await openTarget(path);
    setStatus(`Imported '${path.split("/").pop()}'`);
  });

export async function convertDocuments() {
  const sources = await pickFiles("convertible");
  if (sources.length === 0) return;

  try {
    setStatus("Converting with pandoc...");
    const created: string[] = [];
    for (const source of sources) {
      created.push(await api.pandocImport(app.currentDir, source));
    }
    await refreshEntries();
    if (created.length === 1) await openTarget(created[0]);
    setStatus(`Converted ${created.length} document(s) to Typst`);
  } catch (error) {
    setError(error);
  }
}
