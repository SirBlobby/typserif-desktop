import { invoke } from "@tauri-apps/api/core";

export interface SystemOptions {
  keep_in_tray: boolean;
  launch_at_login: boolean;
}

export const systemOptions = () => invoke<SystemOptions>("system_options");
export const setKeepInTray = (enabled: boolean) => invoke<void>("set_keep_in_tray", { enabled });
export const setLaunchAtLogin = (enabled: boolean) => invoke<void>("set_launch_at_login", { enabled });
