import * as api from "./api";
import type { Caret, ClickSearch, ClickTarget, MarkPosition, MarkRequest, PagePoint } from "./api";
import { app } from "./state.svelte";

export interface CompileInput {
  targetPath: string;
  activePath: string | null;
  editorContent: string;
}

const sentInputs = new Map<number, CompileInput>();
let shown: { seq: number; input: CompileInput } | null = null;

export function resetPreviewSync() {
  sentInputs.clear();
  shown = null;
}

export function recordSentInput(seq: number, input: CompileInput) {
  sentInputs.set(seq, input);
}

export function recordShownResult(seq: number) {
  const input = sentInputs.get(seq);
  if (input) shown = { seq, input };
  for (const sent of sentInputs.keys()) {
    if (sent <= seq) sentInputs.delete(sent);
  }
}

function shownSeq(): number | null {
  if (!app.target || !shown) return null;
  const { input, seq } = shown;
  const unchanged =
    input.targetPath === app.target.path &&
    input.activePath === app.activePath &&
    input.editorContent === app.editorContent;
  return unchanged ? seq : null;
}

export async function previewPointForCursor(offset: number): Promise<PagePoint | null> {
  const seq = shownSeq();
  if (seq === null || !app.activePath || !/\.typ$/i.test(app.activePath)) return null;
  const positions = await api.liveCursor(seq, app.activePath, offset).catch(() => []);
  return positions[0] ?? null;
}

export async function caretForCursor(offset: number): Promise<Caret | null | "outdated"> {
  const seq = shownSeq();
  if (seq === null) return "outdated";
  if (!app.activePath || !/\.typ$/i.test(app.activePath)) return null;
  return api.liveCaret(seq, app.activePath, offset).catch(() => null);
}

export function isPreviewCurrent() {
  return shownSeq() !== null;
}

export async function positionsForMarks(marks: MarkRequest[]): Promise<MarkPosition[] | "outdated"> {
  const seq = shownSeq();
  if (seq === null) return "outdated";
  if (marks.length === 0 || !app.activePath || !/\.typ$/i.test(app.activePath)) return [];
  return api.liveMarks(seq, app.activePath, marks).catch(() => []);
}

export async function sourceForPreviewClick(point: PagePoint, search?: ClickSearch): Promise<ClickTarget | null> {
  const seq = shownSeq();
  return seq === null ? null : api.liveClick(seq, point, search).catch(() => null);
}
