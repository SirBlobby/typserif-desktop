import { get } from "svelte/store";
import type { EditorView } from "@codemirror/view";
import { formatDocument } from "@codemirror/lsp-client";
import { editorSettingsStore } from "./settings";

const WAIT_MS = 1500;
const CHECK_MS = 50;

export async function formatBeforeSave(view: EditorView | null, filePath: string | null) {
  if (!view || !filePath?.toLowerCase().endsWith(".typ") || !get(editorSettingsStore).formatOnSave) return;
  const before = view.state.doc.toString();
  let started = false;
  try {
    started = formatDocument(view);
  } catch {
    return;
  }
  if (!started) return;
  const deadline = Date.now() + WAIT_MS;
  while (Date.now() < deadline && view.state.doc.toString() === before) {
    await new Promise((resolve) => setTimeout(resolve, CHECK_MS));
  }
}
