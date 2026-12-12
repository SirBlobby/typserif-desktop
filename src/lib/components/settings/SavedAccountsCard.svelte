<script lang="ts">
  import Icon from "@iconify/svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import * as api from "#lib/ts/api";
  import { forgetAccount, serverName, switchAccount } from "#lib/ts/account";
  import { app } from "#lib/ts/state.svelte";

  let { onsignin }: { onsignin: () => void } = $props();

  let accounts = $state<api.SavedAccount[]>([]);
  let busy = $state<string | null>(null);

  const others = $derived(accounts.filter((account) => !account.active));

  async function load() {
    accounts = await api.cloudSavedAccounts().catch(() => []);
  }

  async function act(account: api.SavedAccount, action: (account: api.SavedAccount) => Promise<void>) {
    busy = account.key;
    await action(account);
    await load();
    busy = null;
  }

  $effect(() => {
    void app.account;
    load();
  });
</script>

<SettingsCard title="Other accounts">
  {#each others as account (account.key)}
    <div class="flex items-center gap-3 border-b border-[var(--color-line)] px-4 py-3 last:border-b-0">
      <Icon icon="ph:user-circle" class="shrink-0 text-2xl text-[var(--color-ink-muted)]" />
      <div class="min-w-0 flex-1 text-xs">
        <p class="truncate font-semibold">{account.username || account.email}</p>
        <p class="truncate text-[var(--color-ink-muted)]">{account.email} · {serverName(account.server_url)}</p>
      </div>
      <button class="btn btn-secondary" disabled={busy !== null} onclick={() => act(account, switchAccount)}>Switch</button>
      <button class="icon-btn hover:text-[var(--color-danger)]" disabled={busy !== null} title="Sign out of {account.email}" aria-label="Sign out of {account.email}" onclick={() => act(account, forgetAccount)}>
        <Icon icon="ph:sign-out" />
      </button>
    </div>
  {/each}
  <div class="flex items-center gap-3 px-4 py-3">
    <p class="min-w-0 flex-1 text-xs text-[var(--color-ink-muted)]">
      Stay signed in to several accounts, on this server or others. Items you linked with one account only sync while you use that account.
    </p>
    <button class="btn btn-secondary" onclick={onsignin}>
      <Icon icon="ph:user-plus" /> Add account
    </button>
  </div>
</SettingsCard>
