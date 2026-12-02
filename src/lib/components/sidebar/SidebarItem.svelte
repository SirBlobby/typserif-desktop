<script lang="ts">
  import Icon from "@iconify/svelte";

  interface Props {
    label: string;
    icon: string;
    collapsed: boolean;
    active?: boolean;
    color?: string | null;
    title?: string;
    trailingIcon?: string;
    onclick: () => void;
  }

  let { label, icon, collapsed, active = false, color = null, title, trailingIcon, onclick }: Props = $props();
</script>

<button
  {onclick}
  title={title ?? (collapsed ? label : undefined)}
  aria-label={label}
  aria-current={active ? "page" : undefined}
  class="relative flex h-8.5 w-full items-center gap-2.5 rounded-lg text-[13px] transition-colors {collapsed ? 'justify-center px-0' : 'px-2.5'}
    {active
    ? 'bg-[var(--color-accent-soft)] font-medium text-[var(--color-ink)]'
    : 'text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)] hover:text-[var(--color-ink)]'}"
>
  {#if color}
    <span class="flex h-5 w-5 shrink-0 items-center justify-center rounded" style="background-color: {color}26; color: {color};">
      <Icon {icon} class="text-sm" />
    </span>
  {:else}
    <span class="flex h-5 w-5 shrink-0 items-center justify-center">
      <Icon {icon} class="text-base {active ? 'text-[var(--color-accent)]' : ''}" />
    </span>
  {/if}
  {#if !collapsed}
    <span class="min-w-0 flex-1 truncate text-left">{label}</span>
    {#if trailingIcon}<Icon icon={trailingIcon} class="shrink-0 text-xs text-[var(--color-ink-subtle)]" />{/if}
  {/if}
</button>
