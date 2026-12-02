<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { EditorView } from "@codemirror/view";
  import { openFind, openReplace } from "#lib/ts/editor/insert";

  let { view, label }: { view: EditorView | null; label: string } = $props();
</script>

<div class="bar gap-1 px-3">
  <span class="section-label">{label}</span>
  <div class="divider-v"></div>
  <button class="icon-btn" title="Find" aria-label="Find" onclick={() => view && openFind(view)}>
    <Icon icon="ph:magnifying-glass" class="text-base" />
  </button>
  <button class="icon-btn" title="Search and replace" aria-label="Search and replace" onclick={() => view && openReplace(view)}>
    <Icon icon="ph:swap" class="text-base" />
  </button>
</div>
