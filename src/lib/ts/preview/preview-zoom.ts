export type ZoomMode = "auto" | "fit-width" | "fit-page" | "manual";

export const BASE_PAGE_WIDTH = 820;
export const MIN_ZOOM = 0.25;
export const MAX_ZOOM = 4;
export const ZOOM_STEP = 0.1;
export const zoomPresets = [0.5, 0.75, 1, 1.25, 1.5, 2];
export const DEFAULT_PAGE_ASPECT = 297 / 210;

export const fitOptions: { mode: ZoomMode; label: string; icon: string }[] = [
  { mode: "auto", label: "Automatic", icon: "ph:magic-wand" },
  { mode: "fit-width", label: "Fit width", icon: "ph:arrows-out-line-horizontal" },
  { mode: "fit-page", label: "Fit page", icon: "ph:frame-corners" },
];

export interface AvailableSpace {
  width: number;
  height: number;
}

export function clampZoom(zoom: number): number {
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, zoom));
}

export function fittedZoom(mode: ZoomMode, space: AvailableSpace, pageAspect: number): number {
  if (space.width <= 0) return 1;
  const widthZoom = space.width / BASE_PAGE_WIDTH;
  if (mode === "fit-page" && space.height > 0) return Math.min(widthZoom, space.height / (BASE_PAGE_WIDTH * pageAspect));
  if (mode === "auto") return Math.min(1, widthZoom);
  return widthZoom;
}

export function steppedZoom(zoom: number, direction: 1 | -1): number {
  return clampZoom((Math.round(zoom / ZOOM_STEP) + direction) * ZOOM_STEP);
}

export function zoomPercent(zoom: number): number {
  return Math.round(zoom * 100);
}
