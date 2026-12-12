import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { app } from "./state.svelte";

export interface MirrorReport {
  downloaded: number;
  uploaded: number;
  renamed: number;
  trashed_here: number;
  trashed_in_cloud: number;
  folders_created: number;
  problems: string[];
}

export interface MirrorStatus {
  folder: string | null;
  running: boolean;
  last_run_at: string | null;
  last_report: MirrorReport | null;
}

export const DEFAULT_MIRROR_FOLDER = "Typserif";

export const mirrorStatus = () => invoke<MirrorStatus>("mirror_status");
export const setMirrorFolder = (folder: string | null) => invoke<void>("set_mirror_folder", { folder });
export const runMirrorNow = () => invoke<MirrorReport | null>("run_mirror_now");
export const onMirrorFinished = (handler: (report: MirrorReport) => void) =>
  listen<MirrorReport>("mirror://finished", (event) => handler(event.payload));

export function describeReport(report: MirrorReport) {
  const parts = [`${report.downloaded} downloaded`, `${report.uploaded} uploaded`];
  if (report.renamed > 0) parts.push(`${report.renamed} renamed or moved`);
  if (report.trashed_here > 0) parts.push(`${report.trashed_here} moved to the local trash`);
  if (report.trashed_in_cloud > 0) parts.push(`${report.trashed_in_cloud} moved to the cloud trash`);
  if (report.folders_created > 0) parts.push(`${report.folders_created} cloud folders made`);
  return parts.join(", ");
}

export type MirrorRole = "root" | "teams" | "shared";

const TEAMS_FOLDER = "Teams";
const SHARED_FOLDER = "Shared with me";

export async function refreshMirrorFolder() {
  app.mirrorFolder = await mirrorStatus().then((status) => status.folder, () => null);
}

export function mirrorRole(path: string): MirrorRole | null {
  const root = app.mirrorFolder;
  if (!root) return null;
  if (path === root) return "root";
  if (path === `${root}/${TEAMS_FOLDER}`) return "teams";
  if (path === `${root}/${SHARED_FOLDER}`) return "shared";
  return null;
}

export const mirrorLabels: Record<MirrorRole, string> = {
  root: "Kept in sync with Typserif",
  teams: "Your team spaces, kept in sync with Typserif",
  shared: "Items shared with you, kept in sync with Typserif",
};
