<script lang="ts">
  import Modal from "#lib/components/Modal.svelte";
  import { HOTKEY_DEFS, hotkeyText } from "#lib/ts/hotkeys";

  let { onclose, oncustomize }: { onclose: () => void; oncustomize: () => void } = $props();

  const groups = [...new Set(HOTKEY_DEFS.map((hotkey) => hotkey.group))];
</script>

<Modal title="Keyboard shortcuts" icon="ph:keyboard" width="max-w-2xl" {onclose}>
  <div class="grid gap-x-8 gap-y-4 sm:grid-cols-2">
    {#each groups as group (group)}
      <section>
        <h3 class="section-label mb-1">{group}</h3>
        {#each HOTKEY_DEFS.filter((hotkey) => hotkey.group === group) as hotkey (hotkey.id)}
          <p class="flex items-center justify-between gap-3 py-1 text-xs">
            <span>{hotkey.label}</span>
            <kbd class="shrink-0 rounded border border-[var(--color-line)] px-1.5 py-0.5 font-mono text-[10px] text-[var(--color-ink-muted)]">{hotkeyText(hotkey.id)}</kbd>
          </p>
        {/each}
      </section>
    {/each}
  </div>
  {#snippet footer()}
    <button class="btn" onclick={oncustomize}>Change shortcuts</button>
  {/snippet}
</Modal>
