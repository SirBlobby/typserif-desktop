import { invoke } from "@tauri-apps/api/core";
import { blobToBase64, parseScene, type DrawingExporter, type Scene, type ShapeLibrary } from "./scene";

const LIBRARY_SAVE_DELAY_MS = 1000;

export interface LocalDrawing {
  scene: Scene;
  keepPng: boolean;
  hasImages: boolean;
}

export const createDrawingEntry = (parent: string, name: string) =>
  invoke<string>("create_drawing_entry", { parent, name });

export const readSceneFile = (source: string) => invoke<string>("read_scene_file", { source });

export async function readLocalDrawing(path: string): Promise<LocalDrawing> {
  const text = await invoke<string>("read_drawing", { path });
  let images: { keepPng?: boolean; svg?: string } = {};
  try {
    images = JSON.parse(text)?.typserif ?? {};
  } catch {
    images = {};
  }
  return { scene: parseScene(text), keepPng: images.keepPng === true, hasImages: typeof images.svg === "string" };
}

export async function saveLocalDrawing(path: string, exporter: DrawingExporter, keepPng: boolean) {
  const scene = JSON.parse(exporter.sceneJson());
  scene.typserif = {
    keepPng,
    svg: await exporter.svg(),
    ...(keepPng ? { png: await blobToBase64(await exporter.png()) } : {}),
  };
  await invoke("save_drawing", { path, scene: JSON.stringify(scene, null, 2) });
}

export async function localShapeLibrary(): Promise<ShapeLibrary> {
  let items: unknown[] = [];
  try {
    const parsed = JSON.parse(await invoke<string>("read_drawing_library"));
    items = Array.isArray(parsed) ? parsed : [];
  } catch {
    items = [];
  }
  let timer: ReturnType<typeof setTimeout> | undefined;
  let lastSaved = JSON.stringify(items);
  return {
    items,
    save(next) {
      const serialized = JSON.stringify(next);
      if (serialized === lastSaved) return;
      clearTimeout(timer);
      timer = setTimeout(() => {
        lastSaved = serialized;
        invoke("save_drawing_library", { items: serialized }).catch(() => {});
      }, LIBRARY_SAVE_DELAY_MS);
    },
  };
}
