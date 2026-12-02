const FOCUSABLE = 'a[href], button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';

function focusableIn(node: HTMLElement) {
  return [...node.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((element) => element.offsetParent !== null);
}

export function focusTrap(node: HTMLElement) {
  const previous = document.activeElement;
  if (!node.contains(previous)) node.focus();

  function keepInside(event: KeyboardEvent) {
    if (event.key !== "Tab") return;
    const elements = focusableIn(node);
    const first = elements[0];
    const last = elements[elements.length - 1];
    if (!first) return;
    const active = document.activeElement;
    if (event.shiftKey && (active === first || active === node)) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && active === last) {
      event.preventDefault();
      first.focus();
    }
  }

  node.addEventListener("keydown", keepInside);
  return {
    destroy() {
      node.removeEventListener("keydown", keepInside);
      if (previous instanceof HTMLElement && previous.isConnected) previous.focus();
    },
  };
}
