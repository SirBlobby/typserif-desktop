class FileSelection {
  entries = $state<Set<string>>(new Set());
  primary = $state<string | null>(null);
  isDir = $state(false);
  dropTarget = $state<string | null>(null);

  get folder() {
    if (!this.primary) return "";
    if (this.isDir) return this.primary;
    return this.primary.includes("/") ? this.primary.slice(0, this.primary.lastIndexOf("/")) : "";
  }
}

export const fileSelection = new FileSelection();
