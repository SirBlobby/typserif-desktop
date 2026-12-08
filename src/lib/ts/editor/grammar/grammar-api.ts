import { readable } from "svelte/store";
import { reviewRequest } from "#lib/ts/review/client";
import { app } from "#lib/ts/state.svelte";

export interface GrammarSegment {
  text?: string;
  markup?: string;
}

export interface GrammarMatch {
  offset: number;
  length: number;
  message: string;
  short_message: string;
  replacements: string[];
  rule_id: string;
  category: string;
}

let statusRequest: Promise<boolean> | null = null;

export function grammarAvailable(): Promise<boolean> {
  if (!app.account) return Promise.resolve(false);
  statusRequest ??= reviewRequest<{ available: boolean }>("GET", "/grammar")
    .then((status) => status.available === true)
    .catch(() => false);
  return statusRequest;
}

export const grammarAvailableStore = readable(false, (set) => {
  grammarAvailable().then(set);
});

export async function checkGrammar(segments: GrammarSegment[], language: string, signal: AbortSignal): Promise<GrammarMatch[]> {
  const matches = await reviewRequest<GrammarMatch[]>("POST", "/grammar", { segments, language });
  if (signal.aborted) throw new Error("cancelled");
  return matches;
}
