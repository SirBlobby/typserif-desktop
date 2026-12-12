import * as api from "./api";
import type { ShareItem } from "./sharing";
import type { MenuAction } from "./menu-actions";
import { itemTagNames } from "./tags";
import {
  allSortOptions,
  defaultViewFilters,
  parseTimestamp,
  sortByFilters,
  type ViewFilters,
} from "./view-filters";
import { matchesSearch as matchesFilters, type SearchState, type SearchToken } from "./search-filters";
import type {
  CloudDocument,
  CloudFile,
  CloudFolder,
  LinkedDocument,
  LinkedProject,
  ProjectSummary,
} from "./api";

export type CloudKind = "folder" | "project" | "document" | "drawing" | "file";
export type { ViewMode } from "./view-filters";
export type CloudFilters = ViewFilters;

export const defaultCloudFilters: CloudFilters = defaultViewFilters;

export const cloudSortOptions = allSortOptions.filter((option) => option.value !== "size");

export interface CloudEntry {
  key: string;
  kind: CloudKind;
  id: string;
  name: string;
  detail: string;
  role: string | null;
  modified: string | null;
  localPath: string | null;
  thumbnailSvg: string | null;
  syncState: "synced" | "pending" | null;
  color: string | null;
  setColor: ((color: string | null) => void) | null;
  open: () => void;
  actions: MenuAction[];
}

export interface CloudHandlers {
  openFolder: (folder: CloudFolder) => void;
  openLocal: (path: string) => void;
  downloadDocument: (documentId: string, title: string) => void;
  removeDownload: (path: string) => void;
  deleteDocument: (documentId: string) => void;
  openDrawing: (drawing: CloudDocument) => void;
  cloneProject: (projectId: string, name: string) => void;
  deleteProject: (projectId: string) => void;
  publishProject: (projectId: string, name: string) => void;
  renameFolder: (folder: CloudFolder) => void;
  deleteFolder: (folder: CloudFolder) => void;
  setFolderColor: (folder: CloudFolder, color: string | null) => void;
  downloadFile: (fileId: string, name: string) => void;
  openFile: (fileId: string, name: string) => void;
  renameFile: (file: CloudFile) => void;
  deleteFile: (fileId: string) => void;
  share: (item: ShareItem) => void;
  preview: (kind: "document" | "project", id: string, name: string) => void;
  isStarred: (kind: "document" | "project", id: string) => boolean;
  toggleStar: (kind: "document" | "project", id: string) => void;
  canChangeSpace: () => boolean;
  editTags: (kind: CloudKind, id: string, name: string) => void;
}

export function formatShortDate(value: string | null) {
  const time = parseTimestamp(value);
  if (!time) return "";
  return new Date(time).toLocaleDateString(undefined, {
    month: "short",
    day: "numeric",
    year: "numeric",
  });
}

function tagsAction(kind: CloudKind, id: string, name: string, handlers: CloudHandlers): MenuAction {
  return { label: "Tags", icon: "mdi:tag-multiple-outline", color: "text-pink-500", run: () => handlers.editTags(kind, id, name) };
}

function capitalize(value: string) {
  return value.charAt(0).toUpperCase() + value.slice(1);
}

function isOwnedHere(role: string, handlers: CloudHandlers) {
  return role === "owner" && handlers.canChangeSpace();
}

function canShare(role: string, handlers: CloudHandlers) {
  return isOwnedHere(role, handlers) || role === "editor";
}

function shareAction(item: ShareItem, handlers: CloudHandlers): MenuAction {
  return { label: "Share", icon: "mdi:share-variant-outline", color: "text-sky-500", run: () => handlers.share(item) };
}

function previewAction(kind: "document" | "project", id: string, name: string, handlers: CloudHandlers): MenuAction {
  return { label: "Preview", icon: "mdi:eye-outline", color: "text-teal-500", run: () => handlers.preview(kind, id, name) };
}

function starAction(kind: "document" | "project", id: string, handlers: CloudHandlers): MenuAction {
  const starred = handlers.isStarred(kind, id);
  return {
    label: starred ? "Remove from starred" : "Add to starred",
    icon: starred ? "mdi:star" : "mdi:star-outline",
    color: "text-amber-500",
    run: () => handlers.toggleStar(kind, id),
  };
}

export function folderEntry(folder: CloudFolder, handlers: CloudHandlers): CloudEntry {
  return {
    key: `folder:${folder.id}`,
    kind: "folder",
    id: folder.id,
    name: folder.name,
    detail: "Folder",
    role: null,
    modified: null,
    localPath: null,
    thumbnailSvg: null,
    syncState: null,
    color: folder.color ?? null,
    setColor: (color) => handlers.setFolderColor(folder, color),
    open: () => handlers.openFolder(folder),
    actions: [
      { label: "Open", icon: "mdi:folder-open-outline", color: "text-yellow-500", run: () => handlers.openFolder(folder) },
      tagsAction("folder", folder.id, folder.name, handlers),
      ...(handlers.canChangeSpace()
        ? [
            { label: "Rename", icon: "mdi:pencil-outline", color: "text-yellow-500", run: () => handlers.renameFolder(folder) },
            shareAction({ kind: "folder", id: folder.id, name: folder.name }, handlers),
            { label: "Delete", icon: "mdi:trash-can-outline", danger: true, run: () => handlers.deleteFolder(folder) },
          ]
        : []),
    ],
  };
}

export function projectEntry(
  project: ProjectSummary,
  linked: LinkedProject | undefined,
  handlers: CloudHandlers,
): CloudEntry {
  const open = linked
    ? () => handlers.openLocal(linked.path)
    : () => handlers.cloneProject(project.id, project.name);
  const actions: MenuAction[] = [
    linked
      ? { label: "Open", icon: "mdi:open-in-new", color: "text-green-500", run: open }
      : { label: "Download to this device", icon: "mdi:download", color: "text-teal-500", run: open },
  ];
  actions.push(previewAction("project", project.id, project.name, handlers), starAction("project", project.id, handlers), tagsAction("project", project.id, project.name, handlers));
  if (canShare(project.role, handlers)) {
    actions.push(shareAction({ kind: "project", id: project.id, name: project.name }, handlers));
  }
  if (isOwnedHere(project.role, handlers)) {
    actions.push({ label: "Publish as package", icon: "mdi:package-variant-closed", color: "text-indigo-500", run: () => handlers.publishProject(project.id, project.name) });
    actions.push({ label: "Delete", icon: "mdi:trash-can-outline", danger: true, run: () => handlers.deleteProject(project.id) });
  }

  return {
    key: `project:${project.id}`,
    kind: "project",
    id: project.id,
    name: project.name,
    detail: project.role === "owner" ? "Project" : capitalize(project.role),
    role: project.role,
    modified: project.updated_at,
    localPath: linked?.path ?? null,
    thumbnailSvg: null,
    syncState: linked ? (linked.sync_state ?? "synced") : null,
    color: null,
    setColor: null,
    open,
    actions,
  };
}

export function documentEntry(
  document: CloudDocument,
  linked: LinkedDocument | undefined,
  handlers: CloudHandlers,
): CloudEntry {
  const open = linked
    ? () => handlers.openLocal(linked.path)
    : () => handlers.downloadDocument(document.id, document.title);
  const actions: MenuAction[] = [
    linked
      ? { label: "Open", icon: "mdi:open-in-new", color: "text-green-500", run: open }
      : { label: "Download to this device", icon: "mdi:download", color: "text-teal-500", run: open },
  ];
  if (linked) {
    actions.push({ label: "Remove from this device", icon: "mdi:minus-circle-outline", color: "text-orange-500", run: () => handlers.removeDownload(linked.path) });
  }
  actions.push(previewAction("document", document.id, document.title, handlers), starAction("document", document.id, handlers), tagsAction("document", document.id, document.title, handlers));
  if (canShare(document.role, handlers)) {
    actions.push(shareAction({ kind: "document", id: document.id, name: document.title }, handlers));
  }
  if (isOwnedHere(document.role, handlers)) {
    actions.push({ label: "Delete", icon: "mdi:trash-can-outline", danger: true, run: () => handlers.deleteDocument(document.id) });
  }

  return {
    key: `document:${document.id}`,
    kind: "document",
    id: document.id,
    name: document.title,
    detail: document.role === "owner" ? "Document" : capitalize(document.role),
    role: document.role,
    modified: document.updated_at,
    localPath: linked?.path ?? null,
    thumbnailSvg: document.thumbnail_svg ?? null,
    syncState: linked ? (linked.sync_state ?? "synced") : null,
    color: null,
    setColor: null,
    open,
    actions,
  };
}

export function drawingEntry(drawing: CloudDocument, handlers: CloudHandlers): CloudEntry {
  const open = () => handlers.openDrawing(drawing);
  const actions: MenuAction[] = [
    { label: "Open drawing", icon: "mdi:open-in-new", color: "text-green-500", run: open },
    starAction("document", drawing.id, handlers),
    tagsAction("document", drawing.id, drawing.title, handlers),
  ];
  if (canShare(drawing.role, handlers)) {
    actions.push(shareAction({ kind: "document", id: drawing.id, name: drawing.title }, handlers));
  }
  if (isOwnedHere(drawing.role, handlers)) {
    actions.push({ label: "Delete", icon: "mdi:trash-can-outline", danger: true, run: () => handlers.deleteDocument(drawing.id) });
  }
  return {
    key: `drawing:${drawing.id}`,
    kind: "drawing",
    id: drawing.id,
    name: drawing.title,
    detail: drawing.role === "owner" ? "Drawing" : capitalize(drawing.role),
    role: drawing.role,
    modified: drawing.updated_at,
    localPath: null,
    thumbnailSvg: drawing.thumbnail_svg ?? null,
    syncState: null,
    color: null,
    setColor: null,
    open,
    actions,
  };
}

export function fileEntry(file: CloudFile, handlers: CloudHandlers): CloudEntry {
  const addToAssets = () => handlers.downloadFile(file.id, file.name);
  return {
    key: `file:${file.id}`,
    kind: "file",
    id: file.id,
    name: file.name,
    detail: fileKindLabel(file.name),
    role: null,
    modified: file.created_at,
    localPath: null,
    thumbnailSvg: null,
    syncState: null,
    color: null,
    setColor: null,
    open: () => handlers.openFile(file.id, file.name),
    actions: [
      { label: "Open", icon: "mdi:open-in-new", color: "text-green-500", run: () => handlers.openFile(file.id, file.name) },
      { label: "Add to assets", icon: "mdi:download", color: "text-teal-500", run: addToAssets },
      tagsAction("file", file.id, file.name, handlers),
      ...(handlers.canChangeSpace()
        ? [
            { label: "Rename", icon: "mdi:pencil-outline", color: "text-yellow-500", run: () => handlers.renameFile(file) },
            { label: "Delete", icon: "mdi:trash-can-outline", danger: true, run: () => handlers.deleteFile(file.id) },
          ]
        : []),
    ],
  };
}

export function isFontName(name: string) {
  return /\.(ttf|otf|ttc|otc|woff2?)$/i.test(name);
}

function fileKindLabel(name: string) {
  if (api.isImagePath(name)) return "Image";
  if (isFontName(name)) return "Font";
  if (/\.pdf$/i.test(name)) return "PDF";
  return "File";
}

export function fileIcon(name: string) {
  if (api.isImagePath(name)) return "ph:image";
  if (isFontName(name)) return "ph:text-aa";
  if (/\.pdf$/i.test(name)) return "ph:file-pdf";
  return "ph:file";
}

export function matchesSearch(entry: CloudEntry, tokens: SearchToken[], text: string) {
  const states: SearchState[] = ["cloud"];
  if (entry.localPath) states.push("device");
  if (entry.syncState === "pending") states.push("pending");
  if (entry.role && entry.role !== "owner") states.push("shared");
  return matchesFilters({ name: entry.name, kind: entry.kind, modified: entry.modified, role: entry.role, states, tags: itemTagNames(entry.kind === "drawing" ? "document" : entry.kind, entry.id) }, tokens, text, "cloud");
}

export function sortEntries(entries: CloudEntry[], filters: CloudFilters) {
  return sortByFilters(entries, filters, (entry) => entry);
}
