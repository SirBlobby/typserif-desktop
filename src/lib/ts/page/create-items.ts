import type { CreateOption } from "#lib/ts/menu-actions";
import type { DocumentLanguage } from "#lib/ts/document-language";
import { app, serverHas } from "#lib/ts/state.svelte";
import { dialogs, type Dialog } from "./dialogs.svelte";
import { convertDocuments, importZip } from "./entry-actions";

function openDialog(dialog: Dialog, language: DocumentLanguage = "typst") {
  dialogs.createLanguage = language;
  dialogs.current = dialog;
}

const documentItem = (kind: "new-document" | "new-cloud-document"): CreateOption => ({
  label: "Document",
  description: "A Typst or LaTeX document",
  icon: "mdi:file-document-outline",
  color: "text-[var(--color-accent)]",
  run: () => openDialog({ kind }),
});

const latexItem = (kind: "new-document" | "new-cloud-document"): CreateOption => ({
  label: "LaTeX document",
  description: "LaTeX compiled with Tectonic",
  icon: "mdi:sigma",
  color: "text-teal-500",
  run: () => openDialog({ kind }, "latex"),
});

const projectItem = (kind: "new-project" | "new-cloud-project"): CreateOption => ({
  label: "Project",
  description: "Multi-file workspace",
  icon: "mdi:folder-star",
  color: "text-indigo-500",
  run: () => openDialog({ kind }),
});

const drawingItem = (cloud: boolean): CreateOption => ({
  label: "Drawing",
  description: "Excalidraw sketch",
  icon: "mdi:draw",
  color: "text-orange-500",
  run: () => openDialog({ kind: "new-drawing", cloud }),
});

const folderItem = (kind: "new-folder" | "new-cloud-folder"): CreateOption => ({
  label: "Folder",
  description: "Organize your files",
  icon: "mdi:folder-plus",
  color: "text-yellow-500",
  run: () => openDialog({ kind }),
});

export function localCreateItems(): CreateOption[] {
  return [
    documentItem("new-document"),
    latexItem("new-document"),
    projectItem("new-project"),
    drawingItem(false),
    {
      label: "From template",
      description: "Start from a Typst Universe template",
      icon: "mdi:view-grid-plus-outline",
      color: "text-sky-500",
      run: () => (app.scope = "templates"),
    },
    folderItem("new-folder"),
  ];
}

export function localImportItems(): CreateOption[] {
  return [
    { label: "File", description: ".docx, .tex, .md, .html", icon: "mdi:file-import", color: "text-purple-500", run: convertDocuments },
    {
      label: "Word, Google Docs or Notion",
      description: "as a project with pictures",
      icon: "mdi:file-word-outline",
      color: "text-blue-500",
      run: () => openDialog({ kind: "import-document" }),
    },
    { label: "ZIP archive", description: "as a project", icon: "mdi:folder-zip-outline", color: "text-amber-500", run: importZip },
    { label: "Git repository", description: "GitHub, GitLab, Git", icon: "mdi:git", color: "text-orange-500", run: () => openDialog({ kind: "import-git" }) },
  ];
}

export function cloudCreateItems(): CreateOption[] {
  return [
    documentItem("new-cloud-document"),
    latexItem("new-cloud-document"),
    projectItem("new-cloud-project"),
    ...(serverHas("drawings") ? [drawingItem(true)] : []),
    folderItem("new-cloud-folder"),
  ];
}
