import { reviewRequest } from "./client";
import type { VersionSummary } from "./versions";
import { runSync } from "#lib/ts/cloud-sync";
import { app, saveActiveFile } from "#lib/ts/state.svelte";

export interface ProjectVersion extends VersionSummary {
  project_id: string;
  entrypoint: string;
}

export interface SnapshotFile {
  path: string;
  kind: "text" | "binary";
  size: number;
  content_hash: string;
  text: string | null;
}

export const fetchProjectVersions = (projectId: string) =>
  reviewRequest<ProjectVersion[]>("GET", `/projects/${projectId}/versions`);

export const saveProjectVersion = (projectId: string) =>
  reviewRequest<{ created: boolean; version: ProjectVersion | null }>("POST", `/projects/${projectId}/versions`, { label: null });

export const renameProjectVersion = (projectId: string, versionId: string, label: string) =>
  reviewRequest<unknown>("PATCH", `/projects/${projectId}/versions/${versionId}`, { label });

export const fetchVersionFiles = (projectId: string, versionId: string) =>
  reviewRequest<SnapshotFile[]>("GET", `/projects/${projectId}/versions/${versionId}/files`);

export const fetchCurrentFiles = (projectId: string) =>
  reviewRequest<SnapshotFile[]>("GET", `/projects/${projectId}/current-files`);

async function syncOpenProject(path: string) {
  if (app.syncing) throw new Error("The project is syncing. Try again in a moment.");
  await runSync("sync", path);
  if (app.error) throw new Error(app.error);
}

export async function restoreProjectVersion(projectId: string, versionId: string) {
  const path = app.target?.path;
  if (!path) throw new Error("Open the project first");
  if (app.dirty) await saveActiveFile();
  if (app.dirty) throw new Error("The open file could not be saved, so nothing was restored");
  await syncOpenProject(path);
  await reviewRequest<unknown>("POST", `/projects/${projectId}/versions/${versionId}/restore`);
  await syncOpenProject(path);
}
