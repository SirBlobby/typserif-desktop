import { Annotation, ChangeSet, Prec, StateEffect, StateField, Transaction, type ChangeSpec, type EditorState, type Extension, type Text, type TransactionSpec } from "@codemirror/state";
import { EditorView } from "@codemirror/view";
import { ySyncAnnotation, ySyncFacet } from "y-codemirror.next";
import type { CapturedEdit } from "./suggestion-marks";

interface PendingComposition {
  base: Text;
  local: ChangeSet;
}

const COMMIT_DELAY_MS = 30;
const IME_KEY_CODE = 229;

const setPendingComposition = StateEffect.define<PendingComposition | null>();
const commitRequest = Annotation.define<boolean>();

const pendingComposition = StateField.define<PendingComposition | null>({
  create: () => null,
  update(value, transaction) {
    for (const effect of transaction.effects) {
      if (effect.is(setPendingComposition)) return effect.value;
    }
    return value;
  },
});

function localOnly(state: EditorState) {
  const config = state.facet(ySyncFacet);
  const sync = config ? [ySyncAnnotation.of(config)] : [];
  return [...sync, Transaction.addToHistory.of(false)];
}

export function editBetween(before: Text, changes: ChangeSet): CapturedEdit | null {
  let from = Infinity;
  let to = -Infinity;
  let newFrom = Infinity;
  let newTo = -Infinity;
  changes.iterChangedRanges((fromA, toA, fromB, toB) => {
    from = Math.min(from, fromA);
    to = Math.max(to, toA);
    newFrom = Math.min(newFrom, fromB);
    newTo = Math.max(newTo, toB);
  });
  if (!Number.isFinite(from)) return null;
  const after = changes.apply(before);
  return { from, to, original: before.sliceString(from, to), replacement: after.sliceString(newFrom, newTo) };
}

function keepComposing(transaction: Transaction, pending: PendingComposition | null): TransactionSpec {
  const base = pending?.base ?? transaction.startState.doc;
  const local = pending ? pending.local.compose(transaction.changes) : transaction.changes;
  return {
    changes: transaction.changes,
    selection: transaction.selection,
    scrollIntoView: transaction.scrollIntoView,
    effects: [...transaction.effects, setPendingComposition.of({ base, local })],
    annotations: [...localOnly(transaction.startState), Transaction.userEvent.of("input.type.compose")],
  };
}

function rebaseRemote(transaction: Transaction, pending: PendingComposition): TransactionSpec {
  const specs: ChangeSpec[] = [];
  transaction.changes.iterChanges((fromA, toA, _fromB, _toB, inserted) => {
    specs.push({ from: fromA, to: toA, insert: inserted });
  });
  const remote = ChangeSet.of(specs, pending.base.length);
  return {
    changes: remote.map(pending.local, true),
    effects: setPendingComposition.of({ base: remote.apply(pending.base), local: pending.local.map(remote) }),
    annotations: localOnly(transaction.startState),
  };
}

function commit(onCapture: (edit: CapturedEdit) => void, state: EditorState, pending: PendingComposition, extra: ChangeSet | null): TransactionSpec {
  const typed = extra ? pending.local.compose(extra) : pending.local;
  const revert = pending.local.invert(pending.base);
  const edit = editBetween(pending.base, typed);
  if (edit && edit.original !== edit.replacement) queueMicrotask(() => onCapture(edit));
  return {
    changes: revert,
    selection: { anchor: Math.min(revert.mapPos(state.selection.main.head, 1), pending.base.length) },
    effects: setPendingComposition.of(null),
    annotations: localOnly(state),
  };
}

export function filterComposition(transaction: Transaction, onCapture: (edit: CapturedEdit) => void): TransactionSpec | null {
  const pending = transaction.startState.field(pendingComposition, false) ?? null;
  if (transaction.annotation(ySyncAnnotation) !== undefined) {
    return pending && transaction.docChanged ? rebaseRemote(transaction, pending) : null;
  }
  if (transaction.annotation(commitRequest)) {
    return pending ? commit(onCapture, transaction.startState, pending, null) : null;
  }
  if (!transaction.docChanged) return null;
  if (transaction.isUserEvent("input.type.compose")) return keepComposing(transaction, pending);
  if (pending) return commit(onCapture, transaction.startState, pending, transaction.changes);
  return null;
}

export function commitSuggestingComposition(view: EditorView) {
  if (view.state.field(pendingComposition, false)) view.dispatch({ annotations: commitRequest.of(true) });
}

export function compositionTracking(): Extension {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const commitNow = (view: EditorView) => {
    clearTimeout(timer);
    if (view.compositionStarted) return;
    commitSuggestingComposition(view);
  };
  const commitSoon = (view: EditorView) => {
    clearTimeout(timer);
    timer = setTimeout(() => commitNow(view), COMMIT_DELAY_MS);
  };
  return [
    pendingComposition,
    EditorView.domEventHandlers({
      compositionstart() {
        clearTimeout(timer);
        return false;
      },
      compositionend(_event, view) {
        commitSoon(view);
        return false;
      },
      blur(_event, view) {
        commitNow(view);
        return false;
      },
    }),
    Prec.highest(
      EditorView.domEventHandlers({
        keydown(event, view) {
          if (!event.isComposing && event.keyCode !== IME_KEY_CODE) commitNow(view);
          return false;
        },
        mousedown(_event, view) {
          commitNow(view);
          return false;
        },
      }),
    ),
  ];
}
