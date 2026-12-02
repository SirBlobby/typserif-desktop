import type { EditorView } from "@codemirror/view";
import { insertText, prefixLines, wrapSelection } from "#lib/ts/editor-actions";
import { insertList, setSectionLevel } from "#lib/ts/editor/latex-actions";
import { numberLines, setMarkdownHeading, toggleLinePrefix } from "#lib/ts/editor/markdown-actions";
import type { EditorFileKind } from "#lib/ts/editor/file-kind";

const HEADING_LEVELS = [1, 2, 3, 4, 5, 6];

export const formattingCommandIds = [
  "bold",
  "italic",
  "underline",
  "strikethrough",
  "link",
  "numberedList",
  "bulletedList",
  ...HEADING_LEVELS.map((level) => `heading${level}`),
];

function runTypstCommand(view: EditorView, id: string) {
  if (id === "bold") wrapSelection(view, "*", "*", "bold");
  else if (id === "italic") wrapSelection(view, "_", "_", "italic");
  else if (id === "underline") wrapSelection(view, "#underline[", "]", "underlined");
  else if (id === "strikethrough") wrapSelection(view, "#strike[", "]", "struck through");
  else if (id === "link") insertText(view, '#link("https://")[text]');
  else if (id === "numberedList") prefixLines(view, "+ ", "Numbered item");
  else if (id === "bulletedList") prefixLines(view, "- ", "List item");
  else if (id.startsWith("heading")) prefixLines(view, "=".repeat(Number(id.slice(7))) + " ", "Heading");
}

function runMarkdownCommand(view: EditorView, id: string) {
  if (id === "bold") wrapSelection(view, "**", "**", "bold");
  else if (id === "italic") wrapSelection(view, "*", "*", "italic");
  else if (id === "strikethrough") wrapSelection(view, "~~", "~~", "struck");
  else if (id === "link") wrapSelection(view, "[", "](https://)", "link text");
  else if (id === "numberedList") numberLines(view);
  else if (id === "bulletedList") toggleLinePrefix(view, "- ");
  else if (id.startsWith("heading")) setMarkdownHeading(view, Number(id.slice(7)));
}

function runLatexCommand(view: EditorView, id: string) {
  if (id === "bold") wrapSelection(view, "\\textbf{", "}", "bold");
  else if (id === "italic") wrapSelection(view, "\\textit{", "}", "italic");
  else if (id === "underline") wrapSelection(view, "\\underline{", "}", "underlined");
  else if (id === "strikethrough") wrapSelection(view, "\\sout{", "}", "struck through");
  else if (id === "link") wrapSelection(view, "\\href{https://}{", "}", "text");
  else if (id === "numberedList") insertList(view, "enumerate");
  else if (id === "bulletedList") insertList(view, "itemize");
  else if (id.startsWith("heading")) setSectionLevel(view, Math.min(Number(id.slice(7)), 5));
}

export function runFormattingCommand(view: EditorView | null, id: string, fileKind: EditorFileKind) {
  if (!view) return;
  if (fileKind === "latex") runLatexCommand(view, id);
  else if (fileKind === "markdown") runMarkdownCommand(view, id);
  else if (fileKind === "typst") runTypstCommand(view, id);
}
