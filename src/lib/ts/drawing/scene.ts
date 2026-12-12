import type { SceneElement } from "./elements";

export interface DrawingFile {
  id: string;
  mimeType: string;
  dataURL: string;
  created: number;
}

export interface Scene {
  elements: SceneElement[];
  files: Record<string, DrawingFile>;
}

export interface Collaborator {
  pointer?: { x: number; y: number; tool: "pointer" | "laser" };
  button?: "up" | "down";
  selectedElementIds?: Record<string, true>;
  username?: string;
  color?: { background: string; stroke: string };
}

export interface SceneTarget {
  sceneElements(): readonly SceneElement[];
  replaceElements(elements: SceneElement[]): void;
  addFiles(files: DrawingFile[]): void;
  showCollaborators(collaborators: Map<string, Collaborator>): void;
}

export interface ShapeLibrary {
  items: unknown[];
  save(items: readonly unknown[]): void;
}

export interface DrawingExporter {
  svg(): Promise<string>;
  png(): Promise<Blob>;
  sceneJson(): string;
  importScene(text: string): void;
  importShapes(shapes: unknown[]): void;
  isEmpty(): boolean;
}

export const EMPTY_SCENE: Scene = { elements: [], files: {} };

export function parseScene(text: string): Scene {
  try {
    const parsed = JSON.parse(text) as Partial<Scene>;
    return {
      elements: Array.isArray(parsed.elements) ? parsed.elements : [],
      files: parsed.files && typeof parsed.files === "object" ? parsed.files : {},
    };
  } catch {
    return EMPTY_SCENE;
  }
}

export function sceneVersion(elements: readonly SceneElement[]) {
  return elements.reduce((total, element) => total + element.version, 0);
}

export function imageFileName(title: string, extension: "svg" | "png") {
  const base = title.trim().replace(/[\\/:*?"<>|]+/g, "-").replace(/\s+/g, "-") || "drawing";
  return `${base}.${extension}`;
}

export async function blobToBase64(blob: Blob): Promise<string> {
  const bytes = new Uint8Array(await blob.arrayBuffer());
  const chunk = 0x8000;
  let binary = "";
  for (let index = 0; index < bytes.length; index += chunk) {
    binary += String.fromCharCode(...bytes.subarray(index, index + chunk));
  }
  return btoa(binary);
}
