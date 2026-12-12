import { invoke } from "@tauri-apps/api/core";
import { derived, get, writable } from "svelte/store";
import { byName, tagsFor, type Tag, type TagLibrary, type TagTarget } from "./tag-library";

interface DeviceTags {
  tags: Tag[];
  items: { tag_id: string; path: string }[];
}

const tags = writable<Tag[]>([]);
const assignments = writable<Map<string, Set<string>>>(new Map());

export const deviceTagsByPath = derived([tags, assignments], ([list, assigned]) => {
  const result = new Map<string, Tag[]>();
  for (const [path, ids] of assigned) {
    const itemTags = tagsFor(list, ids);
    if (itemTags.length > 0) result.set(path, itemTags);
  }
  return result;
});

export async function loadDeviceTags() {
  try {
    const loaded = await invoke<DeviceTags>("device_tags");
    const assigned = new Map<string, Set<string>>();
    for (const item of loaded.items) {
      if (!assigned.has(item.path)) assigned.set(item.path, new Set());
      assigned.get(item.path)!.add(item.tag_id);
    }
    tags.set(loaded.tags);
    assignments.set(assigned);
  } catch {}
}

export function deviceTagNames(path: string): string[] {
  return (get(deviceTagsByPath).get(path) ?? []).map((tag) => tag.name.toLowerCase());
}

export const deviceTagLibrary: TagLibrary = {
  note: "Tags on this device are kept on this computer.",
  tags,
  assignments,
  key: (target: TagTarget) => target.id,
  async create(name, color) {
    const tag = await invoke<Tag>("device_tag_create", { name, color });
    tags.update((list) => [...list, tag].sort(byName));
    return tag;
  },
  async update(id, changes) {
    const tag = await invoke<Tag>("device_tag_update", { id, name: changes.name ?? null, color: changes.color ?? null });
    tags.update((list) => list.map((existing) => (existing.id === id ? tag : existing)));
  },
  async remove(id) {
    await invoke("device_tag_delete", { id });
    tags.update((list) => list.filter((tag) => tag.id !== id));
    assignments.update((assigned) => {
      for (const ids of assigned.values()) ids.delete(id);
      return new Map(assigned);
    });
  },
  async setItemTag(tagId, target, tagged) {
    await invoke("device_tag_set", { tagId, path: target.id, tagged });
    assignments.update((assigned) => {
      const ids = new Set(assigned.get(target.id) ?? []);
      if (tagged) ids.add(tagId);
      else ids.delete(tagId);
      assigned.set(target.id, ids);
      return new Map(assigned);
    });
  },
};
