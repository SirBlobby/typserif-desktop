<script lang="ts">
  import Icon from "@iconify/svelte";
  import type { Snippet } from "svelte";
  import { focusOnMount } from "#lib/ts/focus-on-mount";

  interface Props {
    label: string;
    icon: string;
    placeholder: string;
    query: string;
    resultCount: number;
    selectedIndex: number;
    hint: string;
    onchoose: (index: number) => void;
    onclose: () => void;
    children: Snippet;
  }

  let { label, icon, placeholder, query = $bindable(), resultCount, selectedIndex = $bindable(), hint, onchoose, onclose, children }: Props = $props();

  let list = $state<HTMLElement | null>(null);

  $effect(() => {
    void selectedIndex;
    list?.querySelector('[aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  });

  function handleKey(event: KeyboardEvent) {
    const actions: Record<string, () => void> = {
      Escape: onclose,
      ArrowDown: () => (selectedIndex = Math.min(selectedIndex + 1, Math.max(0, resultCount - 1))),
      ArrowUp: () => (selectedIndex = Math.max(selectedIndex - 1, 0)),
      Enter: () => onchoose(selectedIndex),
    };
    const action = actions[event.key];
    if (!action) return;
    event.preventDefault();
    event.stopPropagation();
    action();
  }
</script>

<div
  class="fixed inset-0 z-50 flex items-start justify-center p-6 pt-14"
  role="presentation"
  onmousedown={(event) => event.target === event.currentTarget && onclose()}
>
  <div role="dialog" aria-modal="true" aria-label={label} class="flex max-h-full w-full max-w-xl flex-col overflow-hidden rounded-xl border border-[var(--color-line)] bg-[var(--color-surface-raised)] shadow-2xl">
    <div class="flex shrink-0 items-center gap-2 border-b border-[var(--color-line)] px-3">
      <Icon {icon} class="shrink-0 text-lg text-[var(--color-ink-muted)]" />
      <input
        use:focusOnMount
        bind:value={query}
        onkeydown={handleKey}
        aria-label={label}
        {placeholder}
        class="min-w-0 flex-1 border-none bg-transparent py-3 text-sm focus:outline-none focus:ring-0"
      />
    </div>
    <div bind:this={list} role="listbox" aria-label="Results" class="scroll-thin max-h-96 min-h-0 overflow-y-auto py-1">
      {@render children()}
    </div>
    <p class="shrink-0 border-t border-[var(--color-line)] px-3 py-1.5 text-[11px] text-[var(--color-ink-muted)]">{hint}</p>
  </div>
</div>
