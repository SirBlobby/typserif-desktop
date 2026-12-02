import * as Y from "yjs";
import type { Awareness } from "y-protocols/awareness";
import { positionsForMarks } from "#lib/ts/preview-sync.svelte";
import { resolveRange } from "#lib/ts/review/anchors";
import { buildThreads, type CommentView } from "#lib/ts/review/comments";
import type { MarkPosition, MarkRequest } from "#lib/ts/api";

export interface MarkSource {
  doc: Y.Doc;
  text: Y.Text;
  awareness: Awareness;
}

type MarkStyle = { kind: "comment"; threadId: string; active: boolean } | { kind: "cursor"; name: string; color: string };

export type PageMark = MarkPosition & MarkStyle;

type MarkDefinition = { request: MarkRequest; style: MarkStyle };

const DEFAULT_CURSOR_COLOR = "#30bced";

function commentDefinitions(source: MarkSource, comments: CommentView[], activeThread: string | null): MarkDefinition[] {
  const definitions: MarkDefinition[] = [];
  for (const { root } of buildThreads(comments)) {
    const range = root.resolved ? null : resolveRange(source.doc, root);
    if (!range || range.to <= range.from) continue;
    definitions.push({
      request: { id: `comment:${root.id}`, from: range.from, to: range.to },
      style: { kind: "comment", threadId: root.id, active: root.id === activeThread },
    });
  }
  return definitions;
}

function cursorIndex(source: MarkSource, position: unknown): number | null {
  if (!position) return null;
  const absolute = Y.createAbsolutePositionFromRelativePosition(Y.createRelativePositionFromJSON(position), source.doc);
  return absolute && absolute.type === source.text ? absolute.index : null;
}

function cursorDefinitions(source: MarkSource): MarkDefinition[] {
  const definitions: MarkDefinition[] = [];
  for (const [clientId, state] of source.awareness.getStates()) {
    if (clientId === source.awareness.clientID || !state.user) continue;
    const anchor = cursorIndex(source, state.cursor?.anchor);
    const head = cursorIndex(source, state.cursor?.head);
    if (anchor === null || head === null) continue;
    definitions.push({
      request: { id: `cursor:${clientId}`, from: Math.min(anchor, head), to: Math.max(anchor, head), caret: head },
      style: { kind: "cursor", name: state.user.name ?? "Anonymous", color: state.user.color ?? DEFAULT_CURSOR_COLOR },
    });
  }
  return definitions;
}

export class PageMarks {
  shown = $state.raw<PageMark[]>([]);
  private lastRequest = 0;

  async update(source: MarkSource, comments: CommentView[], activeThread: string | null) {
    const request = ++this.lastRequest;
    const definitions = [...cursorDefinitions(source), ...commentDefinitions(source, comments, activeThread)];
    const styles = new Map(definitions.map((definition) => [definition.request.id, definition.style]));
    const positions = await positionsForMarks(definitions.map((definition) => definition.request));
    if (request !== this.lastRequest || positions === "outdated") return;
    this.shown = positions.flatMap((position) => {
      const style = styles.get(position.id);
      return style ? [{ ...position, ...style }] : [];
    });
  }

  clear() {
    this.lastRequest += 1;
    this.shown = [];
  }
}
