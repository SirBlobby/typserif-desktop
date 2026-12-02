<script lang="ts">
  import Icon from "@iconify/svelte";
  import GitSshKey from "./GitSshKey.svelte";
  import { scanHostKey, type ScannedHostKey } from "#lib/ts/git";

  let {
    repoUrl,
    hostKey = $bindable(""),
    useAppKey = $bindable(false),
    trustedFingerprint = null,
  }: {
    repoUrl: string;
    hostKey?: string;
    useAppKey?: boolean;
    trustedFingerprint?: string | null;
  } = $props();

  let scanned = $state<ScannedHostKey | null>(null);
  let scanning = $state(false);
  let error = $state("");

  let trusted = $derived(scanned !== null && scanned.host_key === hostKey);
  let changed = $derived(scanned !== null && trustedFingerprint !== null && scanned.fingerprint !== trustedFingerprint);

  $effect(() => {
    void repoUrl;
    scanned = null;
    hostKey = "";
    error = "";
  });

  async function scan() {
    const scannedUrl = repoUrl;
    scanning = true;
    error = "";
    try {
      const result = await scanHostKey(scannedUrl, useAppKey);
      if (scannedUrl === repoUrl) {
        scanned = result;
        hostKey = "";
      }
    } catch (err) {
      error = String(err);
    }
    scanning = false;
  }
</script>

<div class="flex flex-col gap-3">
  <fieldset class="flex flex-col gap-1.5">
    <legend class="mb-1.5 font-medium text-[var(--color-ink-muted)]">SSH key</legend>
    <label class="flex items-center gap-2">
      <input type="radio" bind:group={useAppKey} value={false} />
      The SSH keys and agent of this computer
    </label>
    <label class="flex items-center gap-2">
      <input type="radio" bind:group={useAppKey} value={true} />
      A separate Typserif Desktop key
    </label>
  </fieldset>

  {#if useAppKey}
    <GitSshKey />
  {/if}

  <div class="flex flex-col gap-2 rounded-lg border border-[var(--color-line)] p-3">
    <div class="flex items-center justify-between gap-3">
      <span class="font-medium text-[var(--color-ink-muted)]">Server key</span>
      <button type="button" class="btn btn-secondary" onclick={scan} disabled={scanning || !repoUrl.trim()}>
        <Icon icon={scanning ? "ph:spinner" : "ph:fingerprint"} class={scanning ? "animate-spin" : ""} />
        Check server key
      </button>
    </div>
    {#if scanned}
      <p class="select-text break-all font-mono">{scanned.fingerprint}</p>
      {#if changed}
        <p class="text-[var(--color-danger)]">This is not the key you trusted before ({trustedFingerprint}). Only continue if the server's owner confirms the new key.</p>
      {/if}
      {#if trusted}
        <p class="flex items-center gap-1 text-[var(--color-success)]"><Icon icon="ph:shield-check" class="text-sm" /> You trust this server key.</p>
      {:else}
        <p class="text-[var(--color-ink-muted)]">Compare this fingerprint with the one your Git server publishes, then trust it.</p>
        <button type="button" class="btn btn-primary self-start" onclick={() => (hostKey = scanned?.host_key ?? "")}>Trust this key</button>
      {/if}
    {:else if trustedFingerprint}
      <p class="select-text break-all font-mono text-[var(--color-ink-muted)]">{trustedFingerprint}</p>
    {:else}
      <p class="text-[var(--color-ink-muted)]">The server key proves that you are talking to the right server.</p>
    {/if}
    {#if error}
      <p class="text-[var(--color-danger)]">{error}</p>
    {/if}
  </div>
</div>
