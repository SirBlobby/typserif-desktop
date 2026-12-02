import { writable } from "svelte/store";
import { exportFormats } from "#lib/ts/export-formats";
import { previewMode, previewModeOptions, setPreviewMode } from "#lib/ts/preview-mode.svelte";
import { previewWindow } from "#lib/ts/preview/preview-window.svelte";
import type { SlashCommand } from "./slash-command-types";

export interface PageActionHandlers {
  isProject: () => boolean;
  exportAs: (format: string) => void;
  save: () => void;
  openAssets: () => void;
  openCitations: () => void;
  openGit: () => void;
  openPageSettings: () => void;
  present: () => void;
  openSpeakerView: () => void;
}

export const pageActionsStore = writable<SlashCommand[]>([]);

export function registerPageActions(actions: SlashCommand[]) {
  pageActionsStore.set(actions);
  return () => pageActionsStore.set([]);
}

function viewCommands(): SlashCommand[] {
  const layouts: SlashCommand[] = previewModeOptions.map((option) => ({
    id: `view-${option.value}`,
    label: option.label,
    description: "Change the layout",
    icon: option.icon,
    group: "View",
    keywords: ["view", "layout", "preview", option.value],
    isAvailable: () => previewWindow.open || previewMode.current !== option.value,
    run: () => {
      previewWindow.open = false;
      setPreviewMode(option.value);
    },
  }));
  return [
    ...layouts,
    {
      id: "view-window",
      label: "Preview in its own window",
      description: "Move the preview into its own window",
      icon: "ph:arrow-square-out",
      group: "View",
      keywords: ["view", "layout", "monitor", "pop out"],
      isAvailable: () => !previewWindow.open,
      run: () => {
        previewWindow.open = true;
      },
    },
  ];
}

function exportCommands(handlers: PageActionHandlers): SlashCommand[] {
  return exportFormats.map((format) => ({
    id: `export-${format.id}`,
    label: `Export as ${format.label}`,
    description: format.pandoc ? "Convert with pandoc" : "Save to a file",
    icon: format.icon,
    group: "File",
    keywords: ["save", "download", format.extension],
    run: () => handlers.exportAs(format.id),
  }));
}

export function buildPageActions(handlers: PageActionHandlers): SlashCommand[] {
  return [
    ...viewCommands(),
    { id: "present", label: "Present", description: "Show the pages as slides", icon: "ph:presentation-chart", group: "View", keywords: ["slides", "fullscreen"], run: handlers.present },
    { id: "speaker", label: "Speaker view", description: "Present in a second window", icon: "ph:chalkboard-teacher", group: "View", keywords: ["slides", "notes", "presenter"], run: handlers.openSpeakerView },
    { id: "save", label: "Save", description: "Save and compile", icon: "ph:floppy-disk", group: "File", keywords: ["compile"], shortcut: "save", run: handlers.save },
    ...exportCommands(handlers),
    { id: "page-settings", label: "Page settings", description: "Paper size, margins and font", icon: "ph:file-text", group: "Tools", keywords: ["margins", "paper", "orientation"], run: handlers.openPageSettings },
    { id: "assets", label: "Images and fonts", description: "Browse and add assets", icon: "ph:images", group: "Tools", keywords: ["assets", "upload"], run: handlers.openAssets },
    { id: "citations", label: "Citations", description: "Add and manage references", icon: "ph:quotes", group: "Tools", keywords: ["bibliography", "zotero", "doi"], run: handlers.openCitations },
    { id: "git", label: "Git sync", description: "Pull and push to a repository", icon: "ph:git-branch", group: "Tools", keywords: ["github", "gitlab", "push", "pull"], isAvailable: handlers.isProject, run: handlers.openGit },
  ];
}
