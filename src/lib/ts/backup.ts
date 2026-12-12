import { invoke } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";

export interface BackupReport {
  files: number;
  cloud_items: number;
  problems: string[];
}

function defaultName() {
  return `Typserif backup ${new Date().toISOString().slice(0, 10)}.zip`;
}

export async function backUpTo(includeCloud: boolean): Promise<BackupReport | null> {
  const destination = await save({ defaultPath: defaultName(), filters: [{ name: "ZIP archive", extensions: ["zip"] }] });
  if (!destination) return null;
  return invoke<BackupReport>("create_backup", { destination, includeCloud });
}
