import { invoke } from "@tauri-apps/api/core";
import { readableTextOn } from "./colors";
import type { ThemeColors } from "./editor-theme";

type Mode = "light" | "dark";

const paletteKeys = [
  "surface", "surface_muted", "surface_sunken", "line", "ink", "ink_muted", "accent", "accent_soft", "danger", "success",
  "editor_background", "editor_text", "cursor", "keyword", "string", "number", "comment", "variable", "function",
] as const;

type Palette = Record<(typeof paletteKeys)[number], string>;

export interface CustomTheme {
  key: string;
  name: string;
  light: Palette;
  dark: Palette;
}

interface ServerTheme {
  id: string;
  name: string;
  light: Record<string, unknown>;
  dark: Record<string, unknown>;
}

interface ThemeLibrary {
  site: ServerTheme[];
  personal: ServerTheme[];
  personal_enabled: boolean;
}

export const CUSTOM_THEME_NAME = "custom";
const STORAGE_KEY = "typst-desktop-custom-themes";
const STYLE_ID = "custom-theme-colors";
const HEX_COLOR = /^#[0-9a-f]{6}$/i;

let currentThemes: CustomTheme[] = [];

function readPalette(colors: Record<string, unknown> | undefined): Palette | null {
  const entries = paletteKeys.map((key) => [key, colors?.[key]] as const);
  if (!entries.every(([, color]) => typeof color === "string" && HEX_COLOR.test(color))) return null;
  return Object.fromEntries(entries) as Palette;
}

function readTheme(key: string, theme: Omit<ServerTheme, "id">): CustomTheme | null {
  const light = readPalette(theme.light);
  const dark = readPalette(theme.dark);
  return light && dark ? { key, name: String(theme.name), light, dark } : null;
}

export async function fetchCustomThemes(): Promise<CustomTheme[]> {
  const library = await invoke<ThemeLibrary>("cloud_themes");
  const personal = library.personal_enabled ? library.personal : [];
  return [
    ...library.site.map((theme) => readTheme(`site:${theme.id}`, theme)),
    ...personal.map((theme) => readTheme(`personal:${theme.id}`, theme)),
  ].filter((theme) => theme !== null);
}

export function storedCustomThemes(): CustomTheme[] {
  try {
    const saved: CustomTheme[] = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "[]");
    currentThemes = saved.map((theme) => readTheme(theme.key, theme)).filter((theme) => theme !== null);
  } catch {
    currentThemes = [];
  }
  return currentThemes;
}

export function storeCustomThemes(themes: CustomTheme[]) {
  currentThemes = themes;
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(themes));
  } catch {}
}

export function isCustomTheme(key: string) {
  return key.startsWith("site:") || key.startsWith("personal:");
}

function findPalette(key: string, mode: Mode) {
  return currentThemes.find((theme) => theme.key === key)?.[mode] ?? null;
}

export function customEditorColors(key: string, mode: Mode): ThemeColors | null {
  const palette = findPalette(key, mode);
  if (!palette) return null;
  const { cursor, keyword, string, number, comment, variable } = palette;
  return { text: palette.editor_text, cursor, keyword, string, number, comment, variable, function: palette.function, heading: palette.accent };
}

function mix(color: string, percent: number, other: string) {
  return `color-mix(in srgb, ${color} ${percent}%, ${other})`;
}

function appColors(palette: Palette, mode: Mode): Record<string, string> {
  const isDark = mode === "dark";
  const raised = isDark ? mix(palette.surface_muted, 94, palette.ink) : mix(palette.surface, 50, "#ffffff");
  return {
    surface: palette.surface,
    "surface-muted": palette.surface_muted,
    "surface-sunken": palette.surface_sunken,
    "surface-raised": raised,
    control: isDark ? mix(palette.surface_muted, 88, "#000000") : raised,
    button: isDark ? mix(palette.surface_muted, 86, palette.ink) : raised,
    canvas: isDark ? mix(palette.surface, 85, "#000000") : palette.surface_sunken,
    editor: palette.editor_background,
    line: palette.line,
    "line-strong": mix(palette.line, 82, palette.ink),
    ink: palette.ink,
    "ink-muted": palette.ink_muted,
    "ink-subtle": mix(palette.ink_muted, 85, palette.surface),
    accent: palette.accent,
    "accent-soft": palette.accent_soft,
    "on-accent": readableTextOn(palette.accent),
    danger: palette.danger,
    "on-danger": readableTextOn(palette.danger),
    success: palette.success,
  };
}

export function showCustomColors(key: string, mode: Mode) {
  document.getElementById(STYLE_ID)?.remove();
  const palette = findPalette(key, mode);
  if (!palette) return;
  const declarations = Object.entries(appColors(palette, mode)).map(([name, color]) => `--color-${name}: ${color};`);
  const style = document.createElement("style");
  style.id = STYLE_ID;
  style.textContent = `:root[data-color-theme="${CUSTOM_THEME_NAME}"] { ${declarations.join(" ")} }`;
  document.head.append(style);
}
