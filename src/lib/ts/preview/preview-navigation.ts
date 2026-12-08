import type { AvailableSpace } from "./preview-zoom";

const PAGE_TOP_GAP = 16;

export function contentSpace(viewport: HTMLElement): AvailableSpace {
  const style = getComputedStyle(viewport);
  return {
    width: viewport.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight),
    height: viewport.clientHeight - parseFloat(style.paddingTop) - parseFloat(style.paddingBottom),
  };
}

export function currentPage(viewport: HTMLElement): number {
  const readingLine = viewport.getBoundingClientRect().top + viewport.clientHeight / 3;
  let current = 0;
  for (const page of viewport.querySelectorAll<HTMLElement>("[data-page]")) {
    if (current > 0 && page.getBoundingClientRect().top > readingLine) break;
    current = Number(page.dataset.page);
  }
  return current;
}

export function scrollToPage(viewport: HTMLElement, pageNumber: number) {
  const page = viewport.querySelector<HTMLElement>(`[data-page="${pageNumber}"]`);
  if (!page) return;
  const offset = page.getBoundingClientRect().top - viewport.getBoundingClientRect().top;
  viewport.scrollTo({ top: viewport.scrollTop + offset - PAGE_TOP_GAP, behavior: "smooth" });
}
