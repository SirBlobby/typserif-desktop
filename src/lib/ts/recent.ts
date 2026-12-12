import { reviewRequest } from "./review/client";
import { app } from "./state.svelte";

export interface RecentItem {
  kind: "document" | "project";
  id: string;
  name: string;
  language: string | null;
  opened_at: string;
}

export function recordOpenedTarget(path: string) {
  if (!app.account) return;
  const document = app.linkedDocuments.find((linked) => linked.path === path);
  const project = app.linkedProjects.find((linked) => linked.path === path);
  const target = document ? `/recent/document/${document.document_id}` : project ? `/recent/project/${project.cloud_project_id}` : null;
  if (target) reviewRequest("PUT", target).catch(() => {});
}

export async function fetchRecent(): Promise<RecentItem[]> {
  try {
    return await reviewRequest<RecentItem[]>("GET", "/recent");
  } catch {
    return [];
  }
}

export function clearCloudRecent() {
  return reviewRequest<void>("DELETE", "/recent");
}
