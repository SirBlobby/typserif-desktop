import { derived, get, writable } from "svelte/store";
import { reviewRequest } from "./review/client";
import { tagColors, type Tag, type TagLibrary } from "./tag-library";

export { tagColors, type Tag };

export type DriveCategory = "folder" | "project" | "document" | "file";

interface TaggedItem {
  tag_id: string;
  item_kind: DriveCategory;
  item_id: string;
}

export interface TagTarget {
  kind: DriveCategory;
  id: string;
  name: string;
}

export const tagsStore = writable<Tag[]>([]);
export const itemTagsStore = writable<Map<string, Set<string>>>(new Map());
export const tagPickerStore = writable<TagTarget | null>(null);

export function itemKey(kind: DriveCategory, id: string) {
  return `${kind}:${id}`;
}

export const tagsByItem = derived([tagsStore, itemTagsStore], ([tags, assignments]) => {
  const byId = new Map(tags.map((tag) => [tag.id, tag]));
  const result = new Map<string, Tag[]>();
  for (const [key, tagIds] of assignments) {
    const itemTags = [...tagIds].map((id) => byId.get(id)).filter((tag): tag is Tag => !!tag);
    if (itemTags.length > 0) result.set(key, itemTags.sort((first, second) => first.name.localeCompare(second.name)));
  }
  return result;
});

function request<T>(url: string, method = "GET", body?: unknown): Promise<T> {
  return reviewRequest<T>(method, url.replace(/^\/api/, ""), body);
}

export async function loadTags() {
  try {
    const overview = await request<{ tags: Tag[]; items: TaggedItem[] }>("/api/tags");
    const assignments = new Map<string, Set<string>>();
    for (const item of overview.items) {
      const key = itemKey(item.item_kind, item.item_id);
      if (!assignments.has(key)) assignments.set(key, new Set());
      assignments.get(key)!.add(item.tag_id);
    }
    tagsStore.set(overview.tags);
    itemTagsStore.set(assignments);
  } catch {}
}

export async function createTag(name: string, color: string): Promise<Tag> {
  const tag = await request<Tag>("/api/tags", "POST", { name, color });
  tagsStore.update((tags) => [...tags, tag].sort((first, second) => first.name.localeCompare(second.name)));
  return tag;
}

export async function updateTag(id: string, changes: { name?: string; color?: string }) {
  const tag = await request<Tag>(`/api/tags/${encodeURIComponent(id)}`, "PATCH", changes);
  tagsStore.update((tags) => tags.map((existing) => (existing.id === id ? tag : existing)));
}

export async function deleteTag(id: string) {
  await request<void>(`/api/tags/${encodeURIComponent(id)}`, "DELETE");
  tagsStore.update((tags) => tags.filter((tag) => tag.id !== id));
  itemTagsStore.update((assignments) => {
    for (const tagIds of assignments.values()) tagIds.delete(id);
    return new Map(assignments);
  });
}

export async function setItemTag(tagId: string, target: TagTarget, tagged: boolean) {
  const url = `/api/tags/${encodeURIComponent(tagId)}/items/${target.kind}/${encodeURIComponent(target.id)}`;
  await request<void>(url, tagged ? "PUT" : "DELETE");
  itemTagsStore.update((assignments) => {
    const key = itemKey(target.kind, target.id);
    const tagIds = new Set(assignments.get(key) ?? []);
    if (tagged) tagIds.add(tagId);
    else tagIds.delete(tagId);
    assignments.set(key, tagIds);
    return new Map(assignments);
  });
}

export function itemTagNames(kind: DriveCategory, id: string): string[] {
  return (get(tagsByItem).get(itemKey(kind, id)) ?? []).map((tag) => tag.name.toLowerCase());
}

export const cloudTagLibrary: TagLibrary = {
  note: "Only you see your tags.",
  tags: tagsStore,
  assignments: itemTagsStore,
  key: (target) => itemKey(target.kind as DriveCategory, target.id),
  create: createTag,
  update: updateTag,
  remove: deleteTag,
  setItemTag: (tagId, target, tagged) => setItemTag(tagId, { ...target, kind: target.kind as DriveCategory }, tagged),
};
