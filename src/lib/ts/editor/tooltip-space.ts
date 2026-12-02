import { tooltips, type EditorView } from "@codemirror/view";

function spaceBelowToolbar(view: EditorView) {
  const page = view.dom.ownerDocument.documentElement;
  const isFloating = view.dom.closest(".fixed") !== null;
  return {
    top: isFloating ? 0 : Math.max(0, view.dom.getBoundingClientRect().top),
    bottom: page.clientHeight,
    left: 0,
    right: page.clientWidth,
  };
}

export const tooltipsInWorkArea = tooltips({ tooltipSpace: spaceBelowToolbar });
