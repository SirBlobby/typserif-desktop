import { get, writable } from "svelte/store";
import { snippet, type Completion, type CompletionContext, type CompletionResult } from "@codemirror/autocomplete";
import type { EditorView } from "@codemirror/view";
import { reviewRequest } from "#lib/ts/review/client";
import type { EditorFileKind } from "./file-kind";

export interface Snippet {
  id: string;
  owner_name: string | null;
  name: string;
  shortcut: string;
  body: string;
  language: "any" | "typst" | "latex";
}

const MINIMUM_TYPED = 2;

export const snippetsStore = writable<Snippet[]>([]);
let loaded = false;

export async function loadSnippets(force = false) {
  if (loaded && !force) return;
  loaded = true;
  try {
    snippetsStore.set(await reviewRequest<Snippet[]>("GET", "/snippets"));
  } catch {
    snippetsStore.set([]);
    loaded = false;
  }
}

export function snippetsFor(fileKind: EditorFileKind): Snippet[] {
  return get(snippetsStore).filter((entry) => entry.language === "any" || entry.language === fileKind);
}

export function toTemplate(body: string) {
  return body.replace(/[{}]/g, (brace) => `\\${brace}`).replace(/\$(\d)/g, (_, field) => `\${${field}}`);
}

export function insertSnippet(view: EditorView, body: string) {
  const selection = view.state.selection.main;
  snippet(toTemplate(body))(view, null, selection.from, selection.to);
  view.focus();
}

function asCompletion(entry: Snippet): Completion {
  return {
    label: entry.shortcut,
    detail: entry.name,
    info: entry.owner_name ? `Snippet from ${entry.owner_name}` : "Your snippet",
    type: "text",
    boost: 5,
    apply: snippet(toTemplate(entry.body)),
  };
}

export function snippetCompletions(fileKind: EditorFileKind) {
  return (context: CompletionContext): CompletionResult | null => {
    const word = context.matchBefore(/[\w-]+/);
    if (!word || (word.to - word.from < MINIMUM_TYPED && !context.explicit)) return null;
    const typed = word.text.toLowerCase();
    const options = snippetsFor(fileKind).filter((entry) => entry.shortcut.startsWith(typed)).map(asCompletion);
    return options.length > 0 ? { from: word.from, options, validFor: /^[\w-]*$/ } : null;
  };
}
