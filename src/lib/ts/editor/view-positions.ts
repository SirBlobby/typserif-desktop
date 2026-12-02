import type { StateEffect } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";

interface ViewPosition {
  cursor: number;
  scroll: StateEffect<unknown>;
}

const positions = new Map<string, ViewPosition>();

export function rememberPosition(key: string, view: EditorView) {
  positions.set(key, { cursor: view.state.selection.main.head, scroll: view.scrollSnapshot() });
}

export function rememberedPosition(key: string) {
  return positions.get(key) ?? null;
}
