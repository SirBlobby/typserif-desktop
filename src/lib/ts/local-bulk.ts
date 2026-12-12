import * as api from "./api";
import type { BrowseEntry } from "./api";
import { library } from "./library.svelte";

export function isStarrable(entry: BrowseEntry) {
  return entry.kind !== "file" && entry.kind !== "drawing";
}

export function allStarred(entries: BrowseEntry[]) {
  const starrable = entries.filter(isStarrable);
  return starrable.length > 0 && starrable.every((entry) => library.isStarred(entry.path));
}

export function setStarred(entries: BrowseEntry[], starred: boolean) {
  for (const entry of entries.filter(isStarrable)) {
    if (library.isStarred(entry.path) !== starred) library.toggleStar({ path: entry.path, kind: entry.kind });
  }
}

export function describeEntries(entries: BrowseEntry[]) {
  return entries.length === 1 ? `'${entries[0].name}'` : `${entries.length} items`;
}

export async function deleteEntries(entries: BrowseEntry[]): Promise<number> {
  let failed = 0;
  for (const entry of entries) {
    try {
      await api.deleteEntry(entry.path);
      library.removed(entry.path);
    } catch {
      failed += 1;
    }
  }
  return failed;
}

export async function moveEntries(entries: BrowseEntry[], destination: string): Promise<number> {
  let failed = 0;
  for (const entry of entries) {
    try {
      library.moved(entry.path, await api.moveEntry(entry.path, destination));
    } catch {
      failed += 1;
    }
  }
  return failed;
}
