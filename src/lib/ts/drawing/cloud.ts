import { invoke } from "@tauri-apps/api/core";
import type { CloudDocument, DocumentContent } from "../api";
import { reviewRequest } from "../review/client";
import { blobToBase64, type DrawingExporter, type ShapeLibrary } from "./scene";

const LIBRARY_SAVE_DELAY_MS = 1000;

interface CloudLibrary {
  account_id: string;
  team_name: string | null;
  items: unknown[];
  can_edit: boolean;
}

export const createCloudDrawing = (title: string, folderId: string | null) =>
  invoke<DocumentContent>("cloud_new_drawing", { title, folderId });

export async function listCloudDrawings(folder: string | null | "shared"): Promise<CloudDocument[]> {
  const query = folder === "shared" ? "?shared=true" : folder ? `?folder_id=${encodeURIComponent(folder)}` : "";
  return reviewRequest<CloudDocument[]>("GET", `/drawings${query}`).catch(() => []);
}

export async function saveCloudDrawingImages(documentId: string, exporter: DrawingExporter, keepPng: boolean) {
  const svg = await exporter.svg();
  const png = keepPng ? await blobToBase64(await exporter.png()) : null;
  await reviewRequest("PUT", `/drawings/${encodeURIComponent(documentId)}/export`, { svg, png });
}

export async function cloudShapeLibrary(documentId: string): Promise<ShapeLibrary> {
  const library = await reviewRequest<CloudLibrary>("GET", `/drawings/library?document_id=${encodeURIComponent(documentId)}`).catch(() => null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let lastSaved = JSON.stringify(library?.items ?? []);
  return {
    items: library?.items ?? [],
    save(items) {
      if (!library?.can_edit) return;
      const serialized = JSON.stringify(items);
      if (serialized === lastSaved) return;
      clearTimeout(timer);
      timer = setTimeout(() => {
        lastSaved = serialized;
        reviewRequest("PUT", "/drawings/library", { account_id: library.account_id, items }).catch(() => {});
      }, LIBRARY_SAVE_DELAY_MS);
    },
  };
}
