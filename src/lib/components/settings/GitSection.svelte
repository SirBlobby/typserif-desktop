<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import SettingsHeader from "./SettingsHeader.svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import GitSshKey from "../git/GitSshKey.svelte";
  import { connectGit, disconnectGit, gitAccounts, GIT_SERVERS, serverName, type GitAccount, type GitProvider } from "#lib/ts/git";

  let { fieldClass }: { fieldClass: string } = $props();

  type AccountProvider = Exclude<GitProvider, "ssh">;

  const accountProviders: AccountProvider[] = ["github", "gitlab", "generic"];

  let accounts = $state<GitAccount[]>([]);
  let loaded = $state(false);
  let provider = $state<AccountProvider>("github");
  let server = $state("");
  let username = $state("");
  let token = $state("");
  let busy = $state(false);
  let error = $state("");

  let details = $derived(GIT_SERVERS[provider]);
  let needsUsername = $derived(provider === "generic");
  let canConnect = $derived(
    !busy && token.trim().length > 0 && (!needsUsername || (server.trim().length > 0 && username.trim().length > 0)),
  );

  async function run(action: () => Promise<unknown>) {
    busy = true;
    error = "";
    try {
      await action();
      accounts = await gitAccounts();
    } catch (err) {
      error = String(err);
    }
    busy = false;
  }

  const connect = () =>
    run(async () => {
      await connectGit({ provider, server: server.trim() || details.server, username, token });
      server = "";
      username = "";
      token = "";
    });

  onMount(async () => {
    await run(async () => {});
    loaded = true;
  });
</script>

<SettingsHeader
  title="Git"
  description="Link projects to a folder in a Git repository, then pull and push changes. A saved account is used for every link to its server that has no token of its own."
  icon="ph:git-branch"
/>
<div class="flex flex-col gap-4">
  <SettingsCard title="Accounts">
    {#if !loaded}
      <p class="px-4 py-3 text-xs text-[var(--color-ink-muted)]">Loading...</p>
    {/if}
    {#each accounts as account (`${account.provider} ${account.server}`)}
      <SettingsRow label={account.username} description="{GIT_SERVERS[account.provider].label} on {serverName(account.server)}">
        <button class="btn btn-secondary" disabled={busy} onclick={() => run(() => disconnectGit(account.provider, account.server))}>Disconnect</button>
      </SettingsRow>
    {/each}
    <SettingsRow label="Add an account" description="Use a token with read and write access to your repositories. It is stored on this computer." stacked>
      <div class="grid w-full gap-2 sm:grid-cols-2">
        <select bind:value={provider} aria-label="Server type" class={fieldClass}>
          {#each accountProviders as option (option)}
            <option value={option}>{GIT_SERVERS[option].label}</option>
          {/each}
        </select>
        <input bind:value={server} aria-label="Server address" placeholder={details.server || "codeberg.org"} class={fieldClass} />
        {#if needsUsername}
          <input bind:value={username} aria-label="User name" autocomplete="off" placeholder="User name" class={fieldClass} />
        {/if}
        <input type="password" bind:value={token} aria-label="Access token" autocomplete="off" placeholder="Access token" class={fieldClass} />
      </div>
    </SettingsRow>
    <div class="flex items-center justify-between gap-3 px-4 py-3">
      {#if details.tokenPage}
        {@const tokenPage = details.tokenPage}
        <button class="flex items-center gap-1 text-xs font-medium text-[var(--color-accent)] hover:underline" onclick={() => openUrl(tokenPage)}>
          Create a token on {details.server}
          <Icon icon="ph:arrow-square-out" />
        </button>
      {:else}
        <span class="text-xs text-[var(--color-ink-muted)]">For Gitea, Forgejo, Codeberg, Bitbucket and others. Needs Git installed.</span>
      {/if}
      <button class="btn btn-primary" disabled={!canConnect} onclick={connect}>{busy ? "Working..." : "Connect"}</button>
    </div>
  </SettingsCard>
  {#if error}
    <p class="text-xs text-[var(--color-danger)]">{error}</p>
  {/if}

  <SettingsCard title="SSH">
    <SettingsRow label="Typserif Desktop key" description="Optional. SSH links use the keys and agent of this computer unless you pick this key." stacked>
      <GitSshKey deletable />
    </SettingsRow>
  </SettingsCard>
</div>
