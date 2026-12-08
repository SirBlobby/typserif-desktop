import { EditorView } from "@codemirror/view";
import * as api from "#lib/ts/api";
import { app, refreshTarget, setError } from "#lib/ts/state.svelte";
import type { EditorFileKind } from "./file-kind";

const UPLOADING_TEXT = "Adding image...";

function extensionFor(file: File): string {
  const fromName = /\.([a-z0-9]+)$/i.exec(file.name)?.[1];
  if (fromName) return fromName.toLowerCase();
  return file.type.split("/")[1]?.replace("jpeg", "jpg").replace("svg+xml", "svg") || "png";
}

function pastedName(file: File): string {
  if (file.name && !/^image\.(png|jpe?g|gif|webp)$/i.test(file.name)) return file.name;
  const stamp = new Date().toISOString().slice(0, 19).replace("T", "-").replaceAll(":", "");
  return `pasted-${stamp}.${extensionFor(file)}`;
}

async function asBase64(file: File): Promise<string> {
  const bytes = new Uint8Array(await file.arrayBuffer());
  let binary = "";
  for (let index = 0; index < bytes.length; index += 0x8000) {
    binary += String.fromCharCode(...bytes.subarray(index, index + 0x8000));
  }
  return btoa(binary);
}

function imageCode(kind: EditorFileKind, name: string) {
  return kind === "latex" ? `\\includegraphics[width=0.8\\linewidth]{${name}}` : `#image("${name}", width: 100%)`;
}

async function addImages(view: EditorView, kind: EditorFileKind, files: File[], position: number) {
  const target = app.target;
  const activePath = app.activePath;
  if (!target || !activePath) return;
  const folder = activePath.includes("/") ? activePath.slice(0, activePath.lastIndexOf("/")) : "";
  view.dispatch({ changes: { from: position, insert: UPLOADING_TEXT } });
  const lines: string[] = [];
  for (const file of files) {
    try {
      const requested = pastedName(file);
      const saved = await api.writeTargetBytes(target.path, folder ? `${folder}/${requested}` : requested, await asBase64(file));
      lines.push(imageCode(kind, saved.split("/").pop() ?? saved));
    } catch (error) {
      setError(error);
    }
  }
  const text = view.state.doc.toString();
  const start = text.indexOf(UPLOADING_TEXT, Math.max(0, position - 200));
  if (start >= 0) view.dispatch({ changes: { from: start, to: start + UPLOADING_TEXT.length, insert: lines.join("\n") } });
  refreshTarget().catch(() => {});
}

function imageFiles(list: FileList | null | undefined): File[] {
  return [...(list ?? [])].filter((file) => file.type.startsWith("image/"));
}

export function imagePaste(kind: EditorFileKind) {
  if (kind !== "typst" && kind !== "latex") return [];
  return EditorView.domEventHandlers({
    paste(event, view) {
      const files = imageFiles(event.clipboardData?.files);
      if (files.length === 0 || view.state.readOnly) return false;
      event.preventDefault();
      const selection = view.state.selection.main;
      if (!selection.empty) view.dispatch({ changes: { from: selection.from, to: selection.to } });
      addImages(view, kind, files, view.state.selection.main.head);
      return true;
    }
  });
}
