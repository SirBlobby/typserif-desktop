import { get, writable } from "svelte/store";
import { closeSearchPanel, searchPanelOpen } from "@codemirror/search";
import { EditorView } from "@codemirror/view";
import { slashSessionStore } from "#lib/ts/editor/slash/slash-session";
import { caretForCursor, isPreviewCurrent, positionsForMarks, sourceForPreviewClick } from "#lib/ts/preview-sync.svelte";
import { app } from "#lib/ts/state.svelte";
import type { Caret, ClickTarget, PagePoint, SelectionBox } from "#lib/ts/api";
import type { VerticalDirection } from "./typing-keys";

export type SourcePopup = { reason: "code" | "error"; message: string };

export type PageGesture = { extend: boolean; clicks: number };

export const CODE_TEXT_MESSAGE = "This text comes from code, so it cannot be typed over in the preview. Edit it here.";
const SEARCH_MESSAGE = "Find in the source";

export const editorRevisionStore = writable(0);

type SourceTarget = Extract<ClickTarget, { kind: "source" }>;

export class PreviewTyping {
  popup = $state.raw<SourcePopup | null>(null);
  caret = $state.raw<Caret | null>(null);
  selection = $state.raw<SelectionBox[]>([]);
  imageSelected = $state(false);

  private lastRequest = 0;
  private moving = false;
  private verticalGoal: { head: number; x: number } | null = null;
  private dragging = false;
  private nextDrag: [PagePoint, PagePoint] | null = null;

  constructor(private editor: () => EditorView | null) {}

  async follow() {
    const request = ++this.lastRequest;
    editorRevisionStore.update((revision) => revision + 1);
    const view = this.editor();
    if (!view || (!view.hasFocus && !get(slashSessionStore))) {
      this.caret = null;
      this.selection = [];
      return;
    }
    if (!this.popup && searchPanelOpen(view.state)) this.openPopup({ reason: "code", message: SEARCH_MESSAGE });
    const { from, to, head, empty } = view.state.selection.main;
    if (empty) this.selection = [];
    const [caret, selected] = await Promise.all([caretForCursor(head), empty ? [] : positionsForMarks([{ id: "selection", from, to }])]);
    if (request !== this.lastRequest) return;
    if (caret !== "outdated") this.caret = caret;
    if (selected !== "outdated") this.selection = selected.flatMap((position) => position.boxes);
  }

  reset() {
    this.lastRequest += 1;
    this.caret = null;
    this.selection = [];
    this.popup = null;
    this.imageSelected = false;
  }

  openPopup(popup: SourcePopup) {
    this.popup = popup;
  }

  closePopup() {
    const view = this.editor();
    if (view) closeSearchPanel(view);
    this.popup = null;
    view?.focus();
  }

  focusEnd() {
    const view = this.editor();
    if (!view) return;
    view.dispatch({ selection: { anchor: view.state.doc.length } });
    view.focus();
  }

  applyGesture(target: SourceTarget, gesture: PageGesture): boolean {
    const view = this.editor();
    if (!view || target.path !== app.activePath) return false;
    const offset = Math.min(target.offset, view.state.doc.length);
    if (gesture.extend) {
      view.dispatch({ selection: { anchor: view.state.selection.main.anchor, head: offset } });
    } else if (gesture.clicks >= 2 && target.editable) {
      const word = gesture.clicks === 2 ? view.state.wordAt(offset) : null;
      const range = word ?? view.state.doc.lineAt(offset);
      view.dispatch({ selection: { anchor: range.from, head: range.to } });
    } else {
      return false;
    }
    view.focus();
    return true;
  }

  async selectBetween(start: PagePoint, end: PagePoint) {
    this.nextDrag = [start, end];
    if (this.dragging) return;
    this.dragging = true;
    while (this.nextDrag) {
      const [from, to] = this.nextDrag;
      this.nextDrag = null;
      await this.selectPoints(from, to);
    }
    this.dragging = false;
  }

  moveVertically(view: EditorView, direction: VerticalDirection, extend: boolean): boolean {
    if (!this.caret || this.popup || !isPreviewCurrent()) return false;
    if (!this.moving) void this.moveToLine(view, this.caret, direction, extend);
    return true;
  }

  private async moveToLine(view: EditorView, caret: Caret, direction: VerticalDirection, extend: boolean) {
    this.moving = true;
    const before = view.state.selection.main;
    const x = this.verticalGoal?.head === before.head ? this.verticalGoal.x : caret.x;
    const target = await sourceForPreviewClick({ page: caret.page, x, y: caret.y + caret.height / 2 }, direction);
    this.moving = false;
    if (target?.kind !== "source" || target.path !== app.activePath || this.editor() !== view) return;
    if (!view.state.selection.main.eq(before)) return;
    const head = Math.min(target.offset, view.state.doc.length);
    this.verticalGoal = { head, x };
    view.dispatch({ selection: { anchor: extend ? before.anchor : head, head } });
  }

  private async selectPoints(start: PagePoint, end: PagePoint) {
    const [from, to] = await Promise.all([sourceForPreviewClick(start, "nearest"), sourceForPreviewClick(end, "nearest")]);
    const view = this.editor();
    if (!view || from?.kind !== "source" || to?.kind !== "source") return;
    if (from.path !== app.activePath || to.path !== app.activePath) return;
    const length = view.state.doc.length;
    view.dispatch({ selection: { anchor: Math.min(from.offset, length), head: Math.min(to.offset, length) } });
    view.focus();
  }
}

export function caretFollower(onchange: () => void) {
  return EditorView.updateListener.of((update) => {
    if (update.selectionSet || update.docChanged || update.focusChanged) onchange();
  });
}
