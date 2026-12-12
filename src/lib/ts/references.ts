import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import { reviewRequest } from "./review/client";

export type Csl = Record<string, unknown>;

export interface ReferenceLibrary {
  id: string;
  name: string;
  is_team: boolean;
  can_edit: boolean;
}

export interface ReferenceItem {
  id: string;
  citation_key: string;
  csl: Csl;
  source: "manual" | "lookup" | "zotero" | "file";
  zotero_library: string | null;
  zotero_key: string | null;
  collections: string[];
  updated_at: string | null;
}

export interface ReferenceCollection {
  id: string;
  name: string;
}

export interface LibraryView {
  account_id: string;
  can_edit: boolean;
  items: ReferenceItem[];
  collections: ReferenceCollection[];
}

export interface ZoteroReference {
  library: string;
  key: string;
  version: number;
}

export interface Incoming {
  csl: Csl;
  zotero: ZoteroReference | null;
}

export interface FieldChange {
  field: string;
  label: string;
  library: string;
  incoming: string;
}

export interface DiffEntry {
  status: "new" | "changed" | "unchanged";
  title: string;
  citation_key: string;
  item_id: string | null;
  changes: FieldChange[];
  incoming: Incoming;
}

export interface RemovedEntry {
  item_id: string;
  title: string;
  citation_key: string;
}

export interface ImportDiff {
  entries: DiffEntry[];
  removed: RemovedEntry[];
}

export type ImportSource =
  | { source: "file"; file_name: string; text: string }
  | { source: "zotero"; library_id: string; collection_key: string | null }
  | { source: "bibliography"; kind: "document" | "project"; item_id: string; file_name: string };

export interface ImportChoices {
  add: Incoming[];
  update: { item_id: string; incoming: Incoming }[];
  remove: string[];
  collection_id: string | null;
}

export interface ImportSummary {
  added: number;
  updated: number;
  removed: number;
}

export function errorMessage(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}

function libraryPath(library: string) {
  return `/references/${encodeURIComponent(library)}`;
}

export const DEVICE_LIBRARY = "device";

export const deviceLibrary: ReferenceLibrary = { id: DEVICE_LIBRARY, name: "On this device", is_team: false, can_edit: true };

const onDevice = (library: string) => library === DEVICE_LIBRARY;

export const fetchCloudLibraries = () => reviewRequest<ReferenceLibrary[]>("GET", "/references");

export async function availableLibraries(signedIn: boolean, serverSupported: boolean): Promise<{ libraries: ReferenceLibrary[]; cloudError: string }> {
  if (!signedIn) return { libraries: [deviceLibrary], cloudError: "" };
  if (!serverSupported) {
    return { libraries: [deviceLibrary], cloudError: "Your Typserif server is too old to show its reference libraries here. Update it to use them." };
  }
  try {
    return { libraries: [deviceLibrary, ...(await fetchCloudLibraries())], cloudError: "" };
  } catch (error) {
    return { libraries: [deviceLibrary], cloudError: `Your Typserif libraries could not be loaded: ${errorMessage(error)}` };
  }
}

export const fetchLibrary = (library: string) =>
  onDevice(library) ? invoke<LibraryView>("device_references") : reviewRequest<LibraryView>("GET", libraryPath(library));

export const addReference = (library: string, csl: Csl, collectionId: string | null) =>
  onDevice(library)
    ? invoke<{ id: string }>("device_reference_add", { csl, collectionId })
    : reviewRequest<{ id: string }>("POST", `${libraryPath(library)}/items`, { csl, collection_id: collectionId });

export const lookUpReference = (library: string, identifier: string, collectionId: string | null) =>
  onDevice(library)
    ? invoke<{ id: string }>("device_reference_lookup", { identifier, collectionId })
    : reviewRequest<{ id: string }>("POST", `${libraryPath(library)}/lookup`, { identifier, collection_id: collectionId });

export const updateReference = (library: string, itemId: string, csl: Csl) =>
  onDevice(library)
    ? invoke<void>("device_reference_update", { itemId, csl })
    : reviewRequest<void>("PUT", `${libraryPath(library)}/items/${encodeURIComponent(itemId)}`, { csl });

export const removeReferences = (library: string, ids: string[]) =>
  onDevice(library) ? invoke<void>("device_references_remove", { ids }) : reviewRequest<void>("POST", `${libraryPath(library)}/items/remove`, { ids });

export const createCollection = (library: string, name: string) =>
  onDevice(library)
    ? invoke<ReferenceCollection>("device_collection_create", { name })
    : reviewRequest<ReferenceCollection>("POST", `${libraryPath(library)}/collections`, { name });

export const renameCollection = (library: string, collectionId: string, name: string) =>
  onDevice(library)
    ? invoke<void>("device_collection_rename", { collectionId, name })
    : reviewRequest<void>("PATCH", `${libraryPath(library)}/collections/${encodeURIComponent(collectionId)}`, { name });

export const deleteCollection = (library: string, collectionId: string) =>
  onDevice(library)
    ? invoke<void>("device_collection_delete", { collectionId })
    : reviewRequest<void>("DELETE", `${libraryPath(library)}/collections/${encodeURIComponent(collectionId)}`);

export const setCollectionMembership = (library: string, collectionId: string, ids: string[], add: boolean) =>
  onDevice(library)
    ? invoke<void>("device_collection_membership", { collectionId, ids, add })
    : reviewRequest<void>("POST", `${libraryPath(library)}/collections/${encodeURIComponent(collectionId)}/items`, { ids, add });

export function previewImport(library: string, fileName: string, text: string) {
  if (onDevice(library)) return invoke<ImportDiff>("device_references_preview_import", { fileName, text });
  return reviewRequest<ImportDiff>("POST", `${libraryPath(library)}/import/preview`, { source: "file", file_name: fileName, text });
}

export const applyImport = (library: string, choices: ImportChoices) =>
  onDevice(library)
    ? invoke<ImportSummary>("device_references_apply_import", { request: choices })
    : reviewRequest<ImportSummary>("POST", `${libraryPath(library)}/import/apply`, choices);

export function exportLibrary(library: string, collectionId: string | null) {
  if (onDevice(library)) return invoke<string>("device_references_export", { collectionId });
  const collection = collectionId ? `&collection=${encodeURIComponent(collectionId)}` : "";
  return reviewRequest<string>("GET", `${libraryPath(library)}/export?format=bibtex${collection}`);
}

export async function saveLibraryAs(library: string, collectionId: string | null): Promise<string | null> {
  const destination = await save({ defaultPath: "references.bib", filters: [{ name: "BibTeX", extensions: ["bib"] }] });
  if (!destination) return null;
  const text = await exportLibrary(library, collectionId);
  await invoke("save_bibliography_file", { destination, text });
  return destination;
}

function text(csl: Csl, field: string) {
  const value = csl[field];
  return typeof value === "string" || typeof value === "number" ? String(value) : "";
}

export function referenceTitle(item: ReferenceItem) {
  return text(item.csl, "title") || "Untitled";
}

export function referenceYear(csl: Csl) {
  const issued = csl.issued as { "date-parts"?: unknown[][] } | undefined;
  const year = issued?.["date-parts"]?.[0]?.[0];
  return year === undefined ? "" : String(year);
}

export function referenceAuthors(csl: Csl) {
  const people = (csl.author ?? csl.editor) as { family?: string; given?: string; literal?: string }[] | undefined;
  if (!Array.isArray(people) || people.length === 0) return "";
  const names = people.map((person) => person.literal ?? person.family ?? "").filter(Boolean);
  if (names.length > 3) return `${names[0]} et al.`;
  return names.join(", ");
}

export function referenceVenue(csl: Csl) {
  return text(csl, "container-title") || text(csl, "publisher");
}

export function matchesQuery(item: ReferenceItem, query: string) {
  const needle = query.trim().toLowerCase();
  if (!needle) return true;
  const haystack = [item.citation_key, referenceTitle(item), referenceAuthors(item.csl), referenceVenue(item.csl), referenceYear(item.csl), text(item.csl, "DOI")]
    .join(" ")
    .toLowerCase();
  return needle.split(/\s+/).every((word) => haystack.includes(word));
}
