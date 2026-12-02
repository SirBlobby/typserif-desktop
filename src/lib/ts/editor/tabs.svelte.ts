import { get } from "svelte/store";
import { editorSettingsStore } from "./settings";

function storageKey(targetPath: string) {
  return `project-tabs:${targetPath}`;
}

function readSaved(targetPath: string): { tabs: string[]; active: string } | null {
  try {
    const saved = JSON.parse(localStorage.getItem(storageKey(targetPath)) ?? "null");
    if (!saved || !Array.isArray(saved.tabs) || typeof saved.active !== "string") return null;
    return { tabs: saved.tabs.filter((tab: unknown) => typeof tab === "string"), active: saved.active };
  } catch {
    return null;
  }
}

class EditorTabs {
  paths = $state<string[]>([]);
  private targetPath = "";
  private active = "";

  restore(targetPath: string, existingFiles: string[]): string | null {
    this.targetPath = targetPath;
    this.active = "";
    const settings = get(editorSettingsStore);
    const saved = settings.multipleTabs && settings.restoreTabs ? readSaved(targetPath) : null;
    this.paths = saved?.tabs.filter((tab) => existingFiles.includes(tab)) ?? [];
    return saved && this.paths.includes(saved.active) ? saved.active : null;
  }

  opened(path: string) {
    const { multipleTabs, maxTabs } = get(editorSettingsStore);
    this.active = path;
    if (!multipleTabs) this.paths = [path];
    else if (!this.paths.includes(path)) this.paths = [...this.paths, path];
    if (maxTabs > 0) {
      while (this.paths.length > maxTabs) {
        const oldest = this.paths.find((tab) => tab !== path);
        this.paths = this.paths.filter((tab) => tab !== oldest);
      }
    }
    this.save();
  }

  close(path: string): string | null {
    const position = this.paths.indexOf(path);
    this.paths = this.paths.filter((tab) => tab !== path);
    this.save();
    return this.paths[Math.min(position, this.paths.length - 1)] ?? null;
  }

  reorder(draggedPath: string, targetPath: string) {
    const targetPosition = this.paths.indexOf(targetPath);
    if (targetPosition < 0 || !this.paths.includes(draggedPath)) return;
    const reordered = this.paths.filter((tab) => tab !== draggedPath);
    reordered.splice(targetPosition, 0, draggedPath);
    this.paths = reordered;
    this.save();
  }

  rename(renamed: (path: string) => string | null) {
    this.paths = this.paths.map((tab) => renamed(tab) ?? tab);
    this.active = renamed(this.active) ?? this.active;
    this.save();
  }

  keepExisting(existingFiles: string[]) {
    const remaining = this.paths.filter((tab) => existingFiles.includes(tab));
    if (remaining.length === this.paths.length) return;
    this.paths = remaining;
    this.save();
  }

  private save() {
    if (!this.targetPath) return;
    try {
      localStorage.setItem(storageKey(this.targetPath), JSON.stringify({ tabs: this.paths, active: this.active }));
    } catch {}
  }
}

export const editorTabs = new EditorTabs();
