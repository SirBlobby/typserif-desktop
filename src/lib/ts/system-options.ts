import { invoke } from "@tauri-apps/api/core";

export interface SystemOptions {
  keep_in_tray: boolean;
  minimize_on_close: boolean;
  launch_at_login: boolean;
}

export const systemOptions = () => invoke<SystemOptions>("system_options");
export const setKeepInTray = (enabled: boolean) => invoke<void>("set_keep_in_tray", { enabled });
export const setMinimizeOnClose = (enabled: boolean) => invoke<void>("set_minimize_on_close", { enabled });
export const setLaunchAtLogin = (enabled: boolean) => invoke<void>("set_launch_at_login", { enabled });
export const quickCaptureEnabled = () => invoke<boolean>("quick_capture_enabled");
export const setQuickCapture = (enabled: boolean) => invoke<void>("set_quick_capture", { enabled });
