<script lang="ts">
  import Icon from "@iconify/svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import AccountAvatar from "#lib/components/AccountAvatar.svelte";
  import { signOut } from "#lib/ts/account";
  import { app } from "#lib/ts/state.svelte";

  interface Props {
    collapsed: boolean;
    onsettings: () => void;
    onsignin: () => void;
  }

  let { collapsed, onsettings, onsignin }: Props = $props();

  let open = $state(false);

  const serverName = $derived((app.settings?.server_url ?? "").replace(/^https?:\/\//, "").replace(/\/+$/, ""));

  function run(action: () => void) {
    open = false;
    action();
  }
</script>

<svelte:window
  onclick={(event) => {
    if (!(event.target as HTMLElement).closest("[data-account-menu]")) open = false;
  }}
  onkeydown={(event) => {
    if (event.key === "Escape") open = false;
  }}
/>

<div class="relative" data-account-menu>
  {#if app.account}
    <button
      class="flex w-full items-center gap-2.5 rounded-lg py-1.5 transition-colors hover:bg-[var(--color-surface-sunken)] {collapsed ? 'justify-center' : 'px-2.5'}"
      title={app.account.username}
      aria-haspopup="menu"
      aria-expanded={open}
      onclick={() => (open = !open)}
    >
      <AccountAvatar />
      {#if !collapsed}
        <span class="min-w-0 flex-1 text-left">
          <span class="block truncate text-[13px] font-medium">{app.account.username}</span>
          <span class="block truncate text-[11px] text-[var(--color-ink-muted)]">{serverName}</span>
        </span>
        <Icon icon="ph:caret-up-down" class="shrink-0 text-sm text-[var(--color-ink-subtle)]" />
      {/if}
    </button>

    {#if open}
      <div role="menu" class="menu absolute bottom-full left-0 z-40 mb-2 w-60">
        <p class="truncate px-2.5 py-1.5 text-[11px] text-[var(--color-ink-muted)]">{app.account.email}</p>
        <div class="menu-separator"></div>
        <button role="menuitem" class="menu-item" onclick={() => run(onsettings)}>
          <Icon icon="ph:gear-six" class="text-sm" />
          Settings
        </button>
        {#if app.settings?.server_url}
          <button role="menuitem" class="menu-item" onclick={() => run(() => openUrl(app.settings!.server_url))}>
            <Icon icon="ph:arrow-square-out" class="text-sm" />
            Open in the browser
          </button>
        {/if}
        <button role="menuitem" class="menu-item menu-item-danger" onclick={() => run(signOut)}>
          <Icon icon="ph:sign-out" class="text-sm" />
          Sign out
        </button>
      </div>
    {/if}
  {:else}
    <button class="btn btn-secondary h-9 w-full {collapsed ? 'px-0' : ''}" title="Connect to a Typserif server" onclick={onsignin}>
      <Icon icon="ph:cloud" class="text-sm" />
      {#if !collapsed}Connect to Typserif{/if}
    </button>
  {/if}
</div>
