<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { EditorView } from "@codemirror/view";
  import { wrapSelection } from "#lib/ts/editor-actions";
  import { insertBlock, openFind, openReplace } from "#lib/ts/editor/insert";
  import {
    currentMarkdownHeading,
    insertCodeBlock,
    insertMarkdownTable,
    markdownHeadingOptions,
    numberLines,
    setMarkdownHeading,
    toggleLinePrefix,
  } from "#lib/ts/editor/markdown-actions";

  let { view }: { view: EditorView | null } = $props();

  type Action = { icon: string; label: string; run: (view: EditorView) => void };

  const wrap = (prefix: string, suffix: string, placeholder: string) => (target: EditorView) =>
    wrapSelection(target, prefix, suffix, placeholder);

  const groups: Action[][] = [
    [
      { icon: "ph:text-b", label: "Bold", run: wrap("**", "**", "bold") },
      { icon: "ph:text-italic", label: "Italic", run: wrap("*", "*", "italic") },
      { icon: "ph:text-strikethrough", label: "Strikethrough", run: wrap("~~", "~~", "struck") },
      { icon: "ph:code", label: "Inline code", run: wrap("`", "`", "code") },
      { icon: "ph:link", label: "Link", run: wrap("[", "](https://)", "link text") },
    ],
    [
      { icon: "ph:list-bullets", label: "Bullet list", run: (target) => toggleLinePrefix(target, "- ") },
      { icon: "ph:list-numbers", label: "Numbered list", run: numberLines },
      { icon: "ph:list-checks", label: "Task list", run: (target) => toggleLinePrefix(target, "- [ ] ") },
      { icon: "ph:quotes", label: "Quote", run: (target) => toggleLinePrefix(target, "> ") },
    ],
    [
      { icon: "ph:code-block", label: "Code block", run: insertCodeBlock },
      { icon: "ph:table", label: "Table", run: insertMarkdownTable },
      { icon: "ph:image", label: "Image", run: wrap("![", "](image.png)", "description") },
      { icon: "ph:minus", label: "Horizontal line", run: (target) => insertBlock(target, "\n---\n") },
    ],
    [
      { icon: "ph:magnifying-glass", label: "Find", run: openFind },
      { icon: "ph:swap", label: "Search and replace", run: openReplace },
    ],
  ];

  let headingLevel = $state(0);

  function changeHeading(level: number) {
    if (view) setMarkdownHeading(view, level);
    headingLevel = level;
  }

  function syncHeading() {
    headingLevel = currentMarkdownHeading(view);
  }
</script>

<svelte:window onkeyup={syncHeading} onmouseup={syncHeading} />

<div class="bar gap-0.5 overflow-x-auto px-2">
  <select
    class="field field-sm h-7 w-auto shrink-0 py-0 shadow-none"
    aria-label="Heading level"
    value={headingLevel}
    onchange={(event) => changeHeading(Number(event.currentTarget.value))}
  >
    {#each markdownHeadingOptions as option (option.level)}
      <option value={option.level}>{option.label}</option>
    {/each}
  </select>
  {#each groups as group}
    <div class="divider-v"></div>
    {#each group as action (action.label)}
      <button class="icon-btn" title={action.label} aria-label={action.label} onclick={() => view && action.run(view)}>
        <Icon icon={action.icon} class="text-base" />
      </button>
    {/each}
  {/each}
</div>
