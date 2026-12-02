<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import ConfirmModal from "../ConfirmModal.svelte";
  import { createSshKey, deleteSshKey, savedSshKey, type SshKey } from "#lib/ts/git";

  let { deletable = false }: { deletable?: boolean } = $props();

  let key = $state<SshKey | null>(null);
  let loaded = $state(false);
  let busy = $state(false);
  let copied = $state(false);
  let confirmDelete = $state(false);
  let error = $state("");

  async function run(action: () => Promise<SshKey | null>) {
    busy = true;
    error = "";
    try {
      key = await action();
    } catch (err) {
      error = String(err);
    }
    busy = false;
  }

  async function copy() {
    if (!key) return;
    try {
      await writeText(key.public_key);
      copied = true;
      setTimeout(() => (copied = false), 1500);
    } catch (err) {
      error = String(err);
    }
  }

  function remove() {
    confirmDelete = false;
    run(async () => {
      await deleteSshKey();
      return null;
    });
  }

  onMount(async () => {
    await run(savedSshKey);
    loaded = true;
  });
</script>

<div class="flex w-full min-w-0 flex-col gap-2 text-xs">
  {#if key}
    <p class="select-text break-all rounded-lg border border-[var(--color-line)] bg-[var(--color-surface-muted)] p-2.5 font-mono">{key.public_key}</p>
    <p class="break-all text-[var(--color-ink-muted)]">Fingerprint: <span class="font-mono">{key.fingerprint}</span></p>
    <p class="text-[var(--color-ink-muted)]">Add this public key to your account on the Git server. The private key stays on this computer.</p>
    <div class="flex gap-2">
      <button type="button" class="btn btn-secondary" onclick={copy}>
        <Icon icon={copied ? "ph:check" : "ph:copy"} />
        {copied ? "Copied" : "Copy public key"}
      </button>
      {#if deletable}
        <button type="button" class="btn btn-ghost text-[var(--color-danger)]" onclick={() => (confirmDelete = true)} disabled={busy}>Delete key</button>
      {/if}
    </div>
  {:else if loaded}
    <p class="text-[var(--color-ink-muted)]">There is no Typserif Desktop key yet.</p>
    <button type="button" class="btn btn-secondary self-start" onclick={() => run(createSshKey)} disabled={busy}>
      <Icon icon={busy ? "ph:spinner" : "ph:key"} class={busy ? "animate-spin" : ""} /> Create key
    </button>
  {/if}
  {#if error}
    <p class="text-[var(--color-danger)]">{error}</p>
  {/if}
</div>

{#if confirmDelete}
  <ConfirmModal
    title="Delete SSH key"
    message="Repositories linked with this key stop syncing until you create a new key and add it to the Git server."
    confirmLabel="Delete"
    onconfirm={remove}
    onclose={() => (confirmDelete = false)}
  />
{/if}
