import { app, refreshCloud, refreshEntries } from "../state.svelte";

export type OpenDrawing =
  | { kind: "local"; path: string; name: string }
  | { kind: "cloud"; id: string; title: string; role: string };

export function isDrawingPath(path: string) {
  return /\.excalidraw$/i.test(path);
}

class DrawingState {
  current = $state<OpenDrawing | null>(null);
  template = $state<string | null>(null);
}

export const openDrawing = new DrawingState();

function show(drawing: OpenDrawing, template: string | null) {
  openDrawing.current = drawing;
  openDrawing.template = template;
  app.view = "drawing";
}

export function openLocalDrawing(path: string, template: string | null = null) {
  const name = path.split("/").pop()?.replace(/\.excalidraw$/i, "") ?? "Drawing";
  show({ kind: "local", path, name }, template);
}

export function openCloudDrawing(id: string, title: string, role: string, template: string | null = null) {
  show({ kind: "cloud", id, title, role }, template);
}

export async function closeDrawing() {
  const closed = openDrawing.current;
  openDrawing.current = null;
  openDrawing.template = null;
  app.view = "files";
  if (closed?.kind === "cloud") await refreshCloud();
  else await refreshEntries();
}
