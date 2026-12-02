import { ViewPlugin, type EditorView } from "@codemirror/view";
import { openUrl } from "@tauri-apps/plugin-opener";
import { highlightCodeBlocks } from "./code-highlight";
import { hoverTooltipTheme } from "./hover-theme";

function elementsWithClass(root: HTMLElement, className: string): HTMLElement[] {
  const descendants = [...root.querySelectorAll<HTMLElement>(`.${className}`)];
  return root.classList.contains(className) ? [root, ...descendants] : descendants;
}

function webAddress(anchor: HTMLAnchorElement): string | null {
  const href = anchor.getAttribute("href") ?? "";
  return /^https?:\/\//i.test(href) ? href : null;
}

function openLinksInBrowser(documentation: HTMLElement) {
  for (const anchor of documentation.querySelectorAll<HTMLAnchorElement>("a[href]")) {
    const address = webAddress(anchor);
    if (!address) {
      anchor.removeAttribute("href");
      continue;
    }
    anchor.addEventListener("click", (event) => {
      event.preventDefault();
      openUrl(address).catch(() => {});
    });
  }
}

function standaloneLink(tooltip: HTMLElement): HTMLAnchorElement | null {
  for (const paragraph of [...tooltip.querySelectorAll("p")].reverse()) {
    const links = paragraph.querySelectorAll<HTMLAnchorElement>("a[href]");
    if (links.length === 1 && paragraph.textContent?.trim() === links[0].textContent?.trim()) return links[0];
  }
  return null;
}

function arrangeHoverTooltip(tooltip: HTMLElement) {
  if (tooltip.querySelector(".cm-lsp-hover-content")) return;
  const docsLink = standaloneLink(tooltip);
  const content = document.createElement("div");
  content.className = "cm-lsp-hover-content";
  content.append(...tooltip.childNodes);
  tooltip.append(content);
  tooltip.closest(".cm-tooltip-hover")?.classList.add("cm-lsp-hover-host");
  if (!docsLink) return;

  const paragraph = docsLink.closest("p");
  docsLink.className = "cm-lsp-docs-link";
  docsLink.textContent = "Open documentation";
  tooltip.append(docsLink);
  paragraph?.remove();
  if (content.lastElementChild?.tagName === "HR") content.lastElementChild.remove();
}

const tooltipPostProcess = ViewPlugin.fromClass(
  class {
    private observer: MutationObserver;

    constructor(view: EditorView) {
      this.observer = new MutationObserver((mutations) => {
        for (const node of mutations.flatMap((mutation) => [...mutation.addedNodes])) {
          if (!(node instanceof HTMLElement)) continue;
          for (const documentation of elementsWithClass(node, "cm-lsp-documentation")) {
            if (documentation.dataset.prepared) continue;
            documentation.dataset.prepared = "true";
            highlightCodeBlocks(documentation, view);
            openLinksInBrowser(documentation);
          }
          for (const tooltip of elementsWithClass(node, "cm-lsp-hover-tooltip")) arrangeHoverTooltip(tooltip);
        }
      });
      this.observer.observe(view.dom, { childList: true, subtree: true });
    }

    destroy() {
      this.observer.disconnect();
    }
  },
);

export const documentationTooltips = [tooltipPostProcess, hoverTooltipTheme];
