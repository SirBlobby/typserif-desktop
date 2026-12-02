<script lang="ts">
  import Icon from "@iconify/svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import * as api from "#lib/ts/api";
  import { renderMarkdown, resolveRelativePath } from "#lib/ts/editor/markdown-preview";

  let {
    content,
    filePath,
    targetPath,
    onopenfile,
  }: {
    content: string;
    filePath: string;
    targetPath: string;
    onopenfile: (path: string) => void;
  } = $props();

  const OPENABLE_LINK = /^(?:https?|mailto):/i;

  let images = $state.raw<Record<string, string>>({});
  const requested = new Set<string>();

  function imageSource(href: string): string | null {
    const path = resolveRelativePath(filePath, href);
    if (path === null || !api.isImagePath(path)) return null;
    const fullPath = `${targetPath}/${path}`;
    if (!requested.has(fullPath)) {
      requested.add(fullPath);
      api
        .readImage(fullPath)
        .then((image) => (images = { ...images, [fullPath]: image.data }))
        .catch(() => {});
    }
    return images[fullPath] ?? null;
  }

  const html = $derived(renderMarkdown(content, imageSource));

  function followLink(event: MouseEvent) {
    const link = (event.target as Element).closest("a");
    if (!link) return;
    event.preventDefault();
    const href = link.getAttribute("href") ?? "";
    if (OPENABLE_LINK.test(href)) {
      openUrl(href).catch(() => {});
      return;
    }
    const path = resolveRelativePath(filePath, href);
    if (path) onopenfile(path);
  }
</script>

<div class="flex h-full flex-col bg-[var(--color-canvas)]">
  <div class="bar gap-2 pl-3 pr-1.5 text-xs">
    <Icon icon="ph:eye" class="text-sm text-[var(--color-ink-subtle)]" />
    <span class="text-[var(--color-ink-muted)]">Markdown preview</span>
  </div>
  <div class="scroll-thin flex-1 overflow-auto px-8 py-6">
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div
      class="markdown mx-auto max-w-[820px] rounded-lg border border-[var(--color-line)] bg-[var(--color-surface)] px-10 py-8 shadow-sm"
      onclick={followLink}
      onauxclick={followLink}
    >
      {@html html}
    </div>
  </div>
</div>

<style>
  .markdown {
    line-height: 1.65;
    overflow-wrap: anywhere;
    user-select: text;
  }

  .markdown :global(:is(h1, h2, h3, h4, h5, h6)) {
    margin: 1.4em 0 0.5em;
    font-weight: 650;
    line-height: 1.3;
  }

  .markdown :global(:first-child) {
    margin-top: 0;
  }

  .markdown :global(h1) { font-size: 1.8em; }
  .markdown :global(h2) { font-size: 1.45em; }
  .markdown :global(h3) { font-size: 1.2em; }

  .markdown :global(:is(p, ul, ol, pre, blockquote, table)) {
    margin: 0.8em 0;
  }

  .markdown :global(ul) { list-style: disc; padding-left: 1.6em; }
  .markdown :global(ol) { list-style: decimal; padding-left: 1.6em; }
  .markdown :global(a) { color: var(--color-accent); text-decoration: underline; }
  .markdown :global(img) { max-width: 100%; }
  .markdown :global(hr) { margin: 1.6em 0; border-color: var(--color-line); }

  .markdown :global(code) {
    border-radius: 4px;
    background: var(--color-surface-sunken);
    padding: 0.1em 0.35em;
    font-family: ui-monospace, monospace;
    font-size: 0.9em;
  }

  .markdown :global(pre) {
    overflow-x: auto;
    border-radius: 8px;
    background: var(--color-surface-sunken);
    padding: 0.9em 1.1em;
  }

  .markdown :global(pre code) {
    background: none;
    padding: 0;
  }

  .markdown :global(blockquote) {
    border-left: 3px solid var(--color-line);
    padding-left: 1em;
    color: var(--color-ink-muted);
  }

  .markdown :global(:is(th, td)) {
    border: 1px solid var(--color-line);
    padding: 0.35em 0.7em;
  }
</style>
