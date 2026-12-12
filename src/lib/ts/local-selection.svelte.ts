export interface ItemSelection {
  selected: boolean;
  selecting: boolean;
  click: (event: MouseEvent) => boolean;
  toggle: () => void;
}

export class LocalSelection {
  paths = $state<Set<string>>(new Set());
  private anchor: string | null = null;

  get count() {
    return this.paths.size;
  }

  get active() {
    return this.paths.size > 0;
  }

  has(path: string) {
    return this.paths.has(path);
  }

  clear() {
    if (this.paths.size > 0) this.paths = new Set();
    this.anchor = null;
  }

  toggle(path: string) {
    const next = new Set(this.paths);
    if (next.has(path)) next.delete(path);
    else next.add(path);
    this.paths = next;
    this.anchor = path;
  }

  selectRange(path: string, ordered: string[]) {
    const start = this.anchor ? ordered.indexOf(this.anchor) : -1;
    const end = ordered.indexOf(path);
    if (start === -1 || end === -1) {
      this.toggle(path);
      return;
    }
    const [from, to] = start < end ? [start, end] : [end, start];
    this.paths = new Set([...this.paths, ...ordered.slice(from, to + 1)]);
  }

  selectAll(ordered: string[]) {
    this.paths = new Set(ordered);
    this.anchor = ordered[0] ?? null;
  }

  retain(available: Set<string>) {
    const kept = [...this.paths].filter((path) => available.has(path));
    if (kept.length !== this.paths.size) this.paths = new Set(kept);
  }

  private handleClick(event: MouseEvent, path: string, ordered: () => string[]) {
    if (event.shiftKey) {
      this.selectRange(path, ordered());
      return true;
    }
    if (event.ctrlKey || event.metaKey || this.active) {
      this.toggle(path);
      return true;
    }
    return false;
  }

  itemSelection(path: string, ordered: () => string[]): ItemSelection {
    return {
      selected: this.paths.has(path),
      selecting: this.paths.size > 0,
      click: (event) => this.handleClick(event, path, ordered),
      toggle: () => this.toggle(path),
    };
  }
}
