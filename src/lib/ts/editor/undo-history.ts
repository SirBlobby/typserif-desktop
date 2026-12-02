import { historyField, redo, undo } from "@codemirror/commands";
import type { EditorState } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { yUndoManagerKeymap } from "y-codemirror.next";

interface SavedHistory {
  text: string;
  history: unknown;
}

const MAX_SAVED_FILES = 50;
const savedHistories = new Map<string, SavedHistory>();

export const historyFields = { history: historyField };

function usesLocalHistory(state: EditorState) {
  return state.field(historyField, false) !== undefined;
}

export function rememberHistory(key: string, state: EditorState) {
  savedHistories.delete(key);
  if (!usesLocalHistory(state)) return;
  savedHistories.set(key, { text: state.doc.toString(), history: state.toJSON(historyFields).history });
  const oldest = savedHistories.keys().next().value;
  if (savedHistories.size > MAX_SAVED_FILES && oldest !== undefined) savedHistories.delete(oldest);
}

export function rememberedHistory(key: string, text: string) {
  const saved = savedHistories.get(key);
  return saved && saved.text === text ? saved.history : null;
}

function runSharedCommand(view: EditorView, key: string) {
  yUndoManagerKeymap.find((binding) => binding.key === key)?.run?.(view);
}

export function undoInFile(view: EditorView) {
  if (usesLocalHistory(view.state)) undo(view);
  else runSharedCommand(view, "Mod-z");
}

export function redoInFile(view: EditorView) {
  if (usesLocalHistory(view.state)) redo(view);
  else runSharedCommand(view, "Mod-y");
}
