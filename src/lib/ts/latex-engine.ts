import { invoke } from "@tauri-apps/api/core";

export interface LatexEngineStatus {
  supported: boolean;
  installed: boolean;
  version: string;
}

export const latexEngineStatus = () => invoke<LatexEngineStatus>("latex_engine_status");
export const installLatexEngine = () => invoke<void>("install_latex_engine");
export const removeLatexEngine = () => invoke<void>("remove_latex_engine");
