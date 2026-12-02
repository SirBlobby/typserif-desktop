<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { EditorView } from "@codemirror/view";
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import { clampMenu } from "#lib/ts/menu-position";
  import { startCommentOnSelection } from "#lib/ts/review/comments";
  import { reviewSessionStore } from "#lib/ts/review/session";

  let { view }: { view: EditorView | null } = $props();

  let menu = $state<{ x: number; y: number } | null>(null);
  let canComment = $derived($reviewSessionStore !== null && $reviewSessionStore.role !== "viewer");

  function openMenu(event: MouseEvent) {
    menu = null;
    if (!view || view.state.selection.main.empty || !view.contentDOM.contains(event.target as Node)) return;
    event.preventDefault();
    menu = { x: event.clientX, y: event.clientY };
  }

  function selectedText(): string {
    if (!view) return "";
    const { from, to } = view.state.selection.main;
    return view.state.doc.sliceString(from, to);
  }

  function copy() {
    menu = null;
    writeText(selectedText()).catch(() => {});
  }

  function cut() {
    const target = view;
    menu = null;
    if (!target) return;
    const { from, to } = target.state.selection.main;
    writeText(selectedText())
      .then(() => target.dispatch({ changes: { from, to }, userEvent: "delete.cut" }))
      .catch(() => {});
  }

  function addComment() {
    menu = null;
    startCommentOnSelection(view, $reviewSessionStore?.text ?? null);
  }
</script>

<svelte:window onclick={() => (menu = null)} oncontextmenu={openMenu} onkeydown={(event) => event.key === "Escape" && (menu = null)} />

{#if menu}
  <div use:clampMenu role="menu" class="menu fixed z-50 w-56" style="left: {menu.x}px; top: {menu.y}px;">
    {#if canComment}
      <button role="menuitem" class="menu-item" onclick={addComment}>
        <Icon icon="ph:chat-circle-text" class="text-sm text-[var(--color-ink-muted)]" />
        Comment on selection
      </button>
      <div class="menu-separator"></div>
    {/if}
    <button role="menuitem" class="menu-item" onclick={cut}>
      <Icon icon="ph:scissors" class="text-sm text-[var(--color-ink-muted)]" />
      Cut
    </button>
    <button role="menuitem" class="menu-item" onclick={copy}>
      <Icon icon="ph:copy" class="text-sm text-[var(--color-ink-muted)]" />
      Copy
    </button>
  </div>
{/if}
