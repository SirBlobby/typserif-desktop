import { get } from "svelte/store";
import type * as Y from "yjs";
import * as api from "./api";
import { reviewSessionStore } from "./review/session";
import { app, setStatus } from "./state.svelte";

interface WrittenFile {
  target: string;
  file: string;
  text: string;
}

const MAX_MERGE_ATTEMPTS = 5;

let lastWritten: WrittenFile | null = null;

export function rememberWritten(target: string, file: string, text: string) {
  lastWritten = { target, file, text };
}

function canEditLiveText() {
  const role = get(reviewSessionStore)?.role;
  return role === "owner" || role === "editor";
}

function replaceChangedPart(text: Y.Text, next: string) {
  const current = text.toString();
  const shortest = Math.min(current.length, next.length);
  let start = 0;
  while (start < shortest && current[start] === next[start]) start++;
  let end = 0;
  while (end < shortest - start && current[current.length - 1 - end] === next[next.length - 1 - end]) end++;
  text.doc?.transact(() => {
    text.delete(start, current.length - start - end);
    text.insert(start, next.slice(start, next.length - end));
  });
}

async function mergeIntoLiveText(text: Y.Text, base: string, outside: string): Promise<boolean> {
  for (let attempt = 0; attempt < MAX_MERGE_ATTEMPTS; attempt++) {
    const live = text.toString();
    const merged = live === base ? outside : await api.mergeTexts(base, live, outside);
    if (merged === null) return false;
    if (text.toString() !== live) continue;
    replaceChangedPart(text, merged);
    return true;
  }
  return false;
}

function copyName(file: string) {
  const dot = file.lastIndexOf(".");
  const time = new Date().toISOString().slice(0, 19).replace("T", " ").replace(/:/g, "-");
  return `${file.slice(0, dot)} (outside edit ${time})${file.slice(dot)}`;
}

export async function takeOutsideEdit() {
  const collab = app.collab;
  const target = app.target?.path;
  const file = app.activePath;
  const written = lastWritten;
  if (!collab || !target || !file || !canEditLiveText()) return;
  if (written?.target !== target || written.file !== file) return;

  const onDisk = await api.readTargetFile(target, file).catch(() => null);
  if (!onDisk?.is_text || onDisk.content === written.text || lastWritten !== written) return;
  if (app.collab !== collab || app.activePath !== file || app.target?.path !== target) return;

  lastWritten = { ...written, text: onDisk.content };
  const base = written.text.replace(/\r\n/g, "\n");
  const outside = onDisk.content.replace(/\r\n/g, "\n");
  if (outside === base || outside === collab.text.toString()) return;

  if (await mergeIntoLiveText(collab.text, base, outside)) {
    setStatus(`Added changes made to '${file}' in another app`);
    return;
  }
  const copy = copyName(file);
  try {
    await api.writeTargetFile(target, copy, onDisk.content);
  } catch (error) {
    lastWritten = written;
    throw error;
  }
  setStatus(`'${file}' was also changed in another app. That version is saved as '${copy}'.`);
}
