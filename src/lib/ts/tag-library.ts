import type { Readable } from "svelte/store";

export interface Tag {
  id: string;
  name: string;
  color: string;
}

export interface TagTarget {
  kind: string;
  id: string;
  name: string;
}

export interface TagLibrary {
  note: string;
  tags: Readable<Tag[]>;
  assignments: Readable<Map<string, Set<string>>>;
  key: (target: TagTarget) => string;
  create: (name: string, color: string) => Promise<Tag>;
  update: (id: string, changes: { name?: string; color?: string }) => Promise<void>;
  remove: (id: string) => Promise<void>;
  setItemTag: (tagId: string, target: TagTarget, tagged: boolean) => Promise<void>;
}

export const tagColors = ["#64748b", "#ef4444", "#f97316", "#eab308", "#22c55e", "#14b8a6", "#3b82f6", "#8b5cf6", "#ec4899"];

export function byName(first: Tag, second: Tag) {
  return first.name.localeCompare(second.name);
}

export function tagsFor(tags: Tag[], assigned: Set<string> | undefined): Tag[] {
  if (!assigned || assigned.size === 0) return [];
  return tags.filter((tag) => assigned.has(tag.id)).sort(byName);
}
