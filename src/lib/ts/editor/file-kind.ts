import { StreamLanguage } from "@codemirror/language";
import type { Extension } from "@codemirror/state";
import { toml } from "@codemirror/legacy-modes/mode/toml";
import { markdown } from "@codemirror/lang-markdown";
import { yaml } from "@codemirror/lang-yaml";
import { bibtex } from "./bibtex-language";

export type EditorFileKind = "typst" | "latex" | "bibtex" | "yaml" | "toml" | "markdown" | "plain";

const commentMarkers: Record<EditorFileKind, string | null> = {
  typst: "//",
  latex: "%",
  bibtex: "%",
  yaml: "#",
  toml: "#",
  markdown: null,
  plain: "#",
};

export function editorFileKind(filePath: string): EditorFileKind {
  const lower = filePath.toLowerCase();
  if (lower.endsWith(".typ")) return "typst";
  if (lower.endsWith(".tex")) return "latex";
  if (lower.endsWith(".bib")) return "bibtex";
  if (lower.endsWith(".yml") || lower.endsWith(".yaml")) return "yaml";
  if (lower.endsWith(".toml")) return "toml";
  if (lower.endsWith(".md")) return "markdown";
  return "plain";
}

export function fileKindLabel(filePath: string) {
  return filePath.includes(".") ? (filePath.split(".").pop() ?? "").toUpperCase() : "Text";
}

export function commentMarkerFor(kind: EditorFileKind) {
  return commentMarkers[kind];
}

export function dataFileLanguage(kind: EditorFileKind): Extension {
  if (kind === "bibtex") return bibtex();
  if (kind === "yaml") return yaml();
  if (kind === "markdown") return markdown();
  if (kind === "toml") return StreamLanguage.define(toml);
  return [];
}
