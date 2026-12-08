import type { EditorView } from "@codemirror/view";

export type SlashGroup = "Snippets" | "Text" | "Lists" | "Insert" | "Math" | "Layout" | "Review" | "View" | "File" | "Tools";

export const slashGroupOrder: SlashGroup[] = ["Text", "Lists", "Insert", "Snippets", "Math", "Layout", "Review", "View", "File", "Tools"];

export interface SlashContext {
  commentMarker: string | null;
}

export interface SlashCommand {
  id: string;
  label: string;
  description: string;
  icon: string;
  group: SlashGroup;
  keywords: string[];
  shortcut?: string;
  isAvailable?: (context: SlashContext) => boolean;
  run: (view: EditorView, context: SlashContext) => void;
}
