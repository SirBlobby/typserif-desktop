import { EditorView } from "@codemirror/view";
import { caretForCursor } from "#lib/ts/preview-sync.svelte";
import type { Caret } from "#lib/ts/api";

export type SourcePopup = { reason: "code" | "error"; message: string };

export const CODE_TEXT_MESSAGE = "This text comes from code, so it cannot be typed over in the preview. Edit it here.";

export class PreviewTyping {
  popup = $state.raw<SourcePopup | null>(null);
  caret = $state.raw<Caret | null>(null);
  private lastRequest = 0;

  constructor(private editor: () => EditorView | null) {}

  async follow() {
    const request = ++this.lastRequest;
    const view = this.editor();
    if (!view?.hasFocus) {
      this.caret = null;
      return;
    }
    const caret = await caretForCursor(view.state.selection.main.head);
    if (request === this.lastRequest && caret !== "outdated") this.caret = caret;
  }

  reset() {
    this.lastRequest += 1;
    this.caret = null;
    this.popup = null;
  }

  openPopup(popup: SourcePopup) {
    this.popup = popup;
  }

  closePopup() {
    this.popup = null;
    this.editor()?.focus();
  }
}

export function caretFollower(onchange: () => void) {
  return EditorView.updateListener.of((update) => {
    if (update.selectionSet || update.docChanged || update.focusChanged) onchange();
  });
}

export const hiddenSourceClass = "fixed left-0 top-0 -z-10 flex h-40 w-[40rem] flex-col overflow-hidden opacity-0 pointer-events-none";

export const sourcePopupClass =
  "fixed bottom-6 left-1/2 z-40 flex h-72 w-[min(48rem,calc(100%-2rem))] -translate-x-1/2 flex-col overflow-hidden rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] shadow-2xl";
