import { invoke } from "@tauri-apps/api/core";
import { reviewRequest } from "./review/client";

export const PERSONAL_LIBRARY = "me";

export interface DeviceFontStyle {
  file_name: string;
  weight: number;
  italic: boolean;
  size_bytes: number;
}

export interface DeviceFontFamily {
  family: string;
  styles: DeviceFontStyle[];
}

export interface CloudFontFile {
  id: string;
  file_name: string;
  weight: number;
  style: string;
  size_bytes: number;
  missing: boolean;
}

export interface CloudFontFamily {
  id: string;
  family: string;
  source: "upload" | "google";
  files: CloudFontFile[];
}

export interface CloudFontLibrary {
  can_edit: boolean;
  families: CloudFontFamily[];
}

export interface GoogleFamily {
  family: string;
  category: string;
  styles: string[];
}

const WEIGHT_NAMES: Record<number, string> = {
  100: "Thin",
  200: "Extra Light",
  300: "Light",
  400: "Regular",
  500: "Medium",
  600: "Semibold",
  700: "Bold",
  800: "Extra Bold",
  900: "Black",
};

export function styleLabel(weight: number, italic: boolean) {
  const name = WEIGHT_NAMES[weight] ?? String(weight);
  if (!italic) return name;
  return weight === 400 ? "Italic" : `${name} Italic`;
}

export const listDeviceFonts = () => invoke<DeviceFontFamily[]>("list_user_fonts");
export const addDeviceFonts = (sources: string[]) => invoke<number>("add_user_fonts", { sources });
export const removeDeviceFonts = (fileNames: string[]) => invoke<void>("remove_user_fonts", { fileNames });
export const deviceFontsFolder = () => invoke<string | null>("user_fonts_folder");
export const searchGoogleFontsOnDevice = (query: string) => invoke<GoogleFamily[]>("google_fonts_search", { query });
export const installGoogleFontOnDevice = (family: string) => invoke<number>("google_fonts_install", { family });
export const downloadCloudFont = (fileId: string, fileName: string) => invoke<void>("cloud_download_font", { fileId, fileName });

function libraryPath(library: string) {
  return `/fonts/libraries/${encodeURIComponent(library)}`;
}

export const fetchCloudFonts = (library: string) => reviewRequest<CloudFontLibrary>("GET", libraryPath(library));

export const removeCloudFamily = (library: string, familyId: string) =>
  reviewRequest<void>("DELETE", `${libraryPath(library)}/families/${encodeURIComponent(familyId)}`);

export const importGoogleFamily = (library: string, family: string) =>
  reviewRequest<{ families: string[] }>("POST", `${libraryPath(library)}/google`, { family });

export const searchGoogleFonts = (query: string) =>
  reviewRequest<GoogleFamily[]>("GET", `/fonts/google?query=${encodeURIComponent(query)}`);

export const googleFontsEnabled = () =>
  reviewRequest<{ google_enabled: boolean }>("GET", "/fonts/policy").then((policy) => policy.google_enabled, () => false);
