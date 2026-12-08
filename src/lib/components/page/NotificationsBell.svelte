<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import { clampMenu } from "#lib/ts/menu-position";
  import {
    loadNotifications,
    markRead,
    notificationsStore,
    openNotification,
    unreadNotificationsStore,
    watchNotifications,
    type NotificationItem,
  } from "#lib/ts/notifications";

  const kindIcons: Record<NotificationItem["kind"], string> = {
    mention: "ph:at",
    assigned: "ph:user-plus",
    reply: "ph:arrow-bend-up-left",
    comment: "ph:chat-circle",
    shared: "ph:share-network",
  };

  let menu = $state<{ top: number; left: number } | null>(null);

  onMount(() => watchNotifications());

  function toggle(event: MouseEvent) {
    event.stopPropagation();
    if (menu) {
      menu = null;
      return;
    }
    const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
    menu = { top: bounds.bottom + 4, left: bounds.right - 320 };
    loadNotifications();
  }

  async function open(item: NotificationItem) {
    menu = null;
    if (!item.read) await markRead([item.id]);
    await openNotification(item);
  }
</script>

<svelte:window onclick={() => (menu = null)} />

<button class="icon-btn relative" onclick={toggle} aria-label="Notifications" title="Notifications" aria-haspopup="menu" aria-expanded={menu !== null}>
  <Icon icon={$unreadNotificationsStore > 0 ? "ph:bell-ringing" : "ph:bell"} />
  {#if $unreadNotificationsStore > 0}
    <span class="absolute -right-0.5 -top-0.5 min-w-[1rem] rounded-full bg-[var(--color-danger)] px-1 text-center text-[10px] font-bold leading-4 text-white">{$unreadNotificationsStore > 99 ? "99+" : $unreadNotificationsStore}</span>
  {/if}
</button>

{#if menu}
  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <div use:clampMenu role="menu" tabindex="-1" class="menu fixed z-50 w-80 p-0" style="top: {menu.top}px; left: {menu.left}px;" onclick={(event) => event.stopPropagation()}>
    <div class="flex items-center justify-between border-b border-[var(--color-line)] px-3 py-2">
      <span class="text-sm font-semibold">Notifications</span>
      {#if $unreadNotificationsStore > 0}
        <button class="text-xs text-[var(--color-accent)] hover:underline" onclick={() => markRead()}>Mark all as read</button>
      {/if}
    </div>
    <div class="max-h-96 overflow-y-auto">
      {#each $notificationsStore as item (item.id)}
        <button role="menuitem" class="flex w-full gap-2 px-3 py-2 text-left hover:bg-[var(--color-surface-sunken)]" onclick={() => open(item)}>
          <Icon icon={kindIcons[item.kind] ?? "ph:bell"} class="mt-0.5 shrink-0 text-sm text-[var(--color-ink-muted)]" />
          <span class="min-w-0 flex-1">
            <span class="block text-sm {item.read ? '' : 'font-semibold'}">{item.summary}</span>
            {#if item.preview}<span class="block truncate text-xs text-[var(--color-ink-muted)]">{item.preview}</span>{/if}
          </span>
          {#if !item.read}<span class="mt-1.5 h-2 w-2 shrink-0 rounded-full bg-[var(--color-accent)]"></span>{/if}
        </button>
      {:else}
        <p class="px-3 py-6 text-center text-sm text-[var(--color-ink-muted)]">You are all caught up.</p>
      {/each}
    </div>
  </div>
{/if}
