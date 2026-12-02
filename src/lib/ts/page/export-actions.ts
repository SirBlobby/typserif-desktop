import { Image } from "@tauri-apps/api/image";
import { writeImage, writeText } from "@tauri-apps/plugin-clipboard-manager";
import { save } from "@tauri-apps/plugin-dialog";
import { app, saveAndCompile, setError, setStatus } from "#lib/ts/state.svelte";
import * as api from "#lib/ts/api";
import { isLatexPath } from "#lib/ts/document-language";
import { exportFormat } from "#lib/ts/export-formats";

export async function exportAs(formatId: string) {
  const format = exportFormat(formatId);
  if (!app.target || !format) return;

  const sourceFile = format.id === "typ" ? app.activePath : null;
  const baseName = (sourceFile ?? app.target.path).split("/").pop() ?? "document";
  const extension = sourceFile && isLatexPath(sourceFile) ? "tex" : format.extension;
  const destination = await save({
    defaultPath: `${baseName.replace(/\.(typ|tex)$/i, "")}.${extension}`,
    filters: [{ name: format.label, extensions: [extension] }],
  });
  if (!destination) return;

  try {
    if (app.dirty && !app.collabIntent) await saveAndCompile();
    setStatus(`Exporting ${format.label}...`);
    await api.exportTarget(app.target.path, format.id, destination, sourceFile);
    setStatus(`Exported to ${destination}`);
  } catch (error) {
    setError(error);
  }
}

async function pngBytesToRgba(bytes: Uint8Array) {
  const blob = new Blob([new Uint8Array(bytes)], { type: "image/png" });
  const bitmap = await createImageBitmap(blob);
  const canvas = document.createElement("canvas");
  canvas.width = bitmap.width;
  canvas.height = bitmap.height;
  const context = canvas.getContext("2d");
  if (!context) throw new Error("Could not create canvas context");
  context.drawImage(bitmap, 0, 0);
  const { data } = context.getImageData(0, 0, canvas.width, canvas.height);
  return { rgba: new Uint8Array(data.buffer), width: canvas.width, height: canvas.height };
}

export async function copyAs(format: string) {
  if (!app.target) return;

  try {
    if (format === "png") {
      const bytes = await api.renderTargetPng(app.target.path);
      const { rgba, width, height } = await pngBytesToRgba(new Uint8Array(bytes));
      const image = await Image.new(rgba, width, height);
      await writeImage(image);
    } else if (format === "svg") {
      const svg = app.compiled?.pages[0];
      if (!svg) {
        setStatus("Nothing to copy yet");
        return;
      }
      await writeText(svg);
    }
    setStatus(`Copied ${format.toUpperCase()} to clipboard`);
  } catch (error) {
    setError(error);
  }
}
