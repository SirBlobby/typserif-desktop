import { Prec, type Extension } from "@codemirror/state";
import type { KeybindMode } from "./settings";

export async function keybindModeExtension(mode: KeybindMode): Promise<Extension> {
  if (mode === "vim") {
    const { vim } = await import("@replit/codemirror-vim");
    return Prec.highest(vim({ status: true }));
  }
  if (mode === "emacs") {
    const { emacs } = await import("@replit/codemirror-emacs");
    return Prec.highest(emacs());
  }
  return [];
}
