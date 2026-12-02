const FIRST_PAGES = [1, 2, 3];
const visible = new Set<number>();

export function visiblePages(): number[] {
  return visible.size > 0 ? [...visible].sort((first, second) => first - second) : FIRST_PAGES;
}

export function trackVisible(node: HTMLElement, page: number) {
  const observer = new IntersectionObserver((entries) => {
    if (entries[entries.length - 1].isIntersecting) visible.add(page);
    else visible.delete(page);
  });
  observer.observe(node);
  return {
    destroy() {
      observer.disconnect();
      visible.delete(page);
    },
  };
}
