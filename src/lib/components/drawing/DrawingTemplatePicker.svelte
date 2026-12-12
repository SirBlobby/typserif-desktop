<script lang="ts">
  import Icon from "@iconify/svelte";
  import { builtInTemplates } from "#lib/ts/drawing/templates";

  let { template = $bindable() }: { template: string } = $props();
</script>

<div class="flex flex-col gap-1.5 text-xs">
  <span class="font-medium text-[var(--color-ink-muted)]">Start from</span>
  <div class="grid grid-cols-2 gap-2" role="radiogroup" aria-label="Template">
    {#each builtInTemplates as option (option.id)}
      <button
        type="button"
        role="radio"
        aria-checked={template === option.id}
        onclick={() => (template = option.id)}
        class="flex items-start gap-2 rounded-md border px-3 py-2 text-left transition-colors
          {template === option.id
            ? 'border-[var(--color-accent)] bg-[var(--color-accent-soft)] text-[var(--color-ink)]'
            : 'border-[var(--color-line)] text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]'}"
      >
        <Icon icon={option.icon} class="mt-0.5 shrink-0 text-base text-orange-500" />
        <span>
          <span class="block font-medium text-[var(--color-ink)]">{option.name}</span>
          <span class="block">{option.description}</span>
        </span>
      </button>
    {/each}
  </div>
</div>
