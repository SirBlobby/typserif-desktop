<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "#lib/ts/api";
  import {
    fetchLinkStatus,
    fromLocalInputValue,
    saveLinkSettings,
    shareRoles,
    toLocalInputValue,
    type LinkStatus,
    type ShareItem,
  } from "#lib/ts/sharing";

  let { item, canManage }: { item: ShareItem; canManage: boolean } = $props();

  let publicRole = $state("none");
  let hasPassword = $state(false);
  let expired = $state(false);
  let password = $state("");
  let expiresAt = $state("");
  let loaded = $state(false);
  let saving = $state(false);
  let saved = $state(false);
  let problem = $state("");

  function show(status: LinkStatus | null) {
    publicRole = status?.public_role ?? "none";
    hasPassword = status?.requires_password ?? false;
    expired = status?.expired ?? false;
    expiresAt = toLocalInputValue(status?.expires_at ?? null);
    password = "";
  }

  async function save(removePassword = false) {
    saving = true;
    saved = false;
    problem = "";
    try {
      show(
        await saveLinkSettings(item, {
          public_role: publicRole,
          password: removePassword ? undefined : password || undefined,
          remove_password: removePassword || undefined,
          expires_at: fromLocalInputValue(expiresAt),
        }),
      );
      saved = true;
    } catch (error) {
      problem = api.errorMessage(error);
    }
    saving = false;
  }

  onMount(async () => {
    try {
      show(await fetchLinkStatus(item));
      loaded = true;
    } catch (error) {
      problem = api.errorMessage(error);
    }
  });
</script>

<section class="flex flex-col gap-2.5">
  <h3 class="section-label">Anyone with the link</h3>
  {#if loaded}
    <div class="flex items-center gap-3">
      <p class="flex-1 text-xs text-[var(--color-ink-muted)]">
        {publicRole === "none" ? "Only people with access can open it." : "People do not need an account."}
        {expired ? "This link has expired." : ""}
      </p>
      <select bind:value={publicRole} disabled={!canManage} aria-label="Link access" class="field field-sm w-auto">
        <option value="none">Off</option>
        {#each shareRoles as option (option.value)}<option value={option.value}>{option.label}</option>{/each}
      </select>
    </div>
    {#if canManage && publicRole !== "none"}
      <div class="grid grid-cols-2 gap-3 text-xs text-[var(--color-ink-muted)]">
        <label>
          {hasPassword ? "New password" : "Password (optional)"}
          <input type="password" autocomplete="new-password" bind:value={password} class="field field-sm mt-1" />
        </label>
        <label>
          Expires (optional)
          <input type="datetime-local" bind:value={expiresAt} class="field field-sm mt-1" />
        </label>
      </div>
    {/if}
    {#if canManage}
      <div class="flex items-center justify-end gap-2">
        {#if saved}<span class="mr-auto text-xs text-[var(--color-success)]">Link settings saved</span>{/if}
        {#if hasPassword}
          <button class="btn btn-ghost" disabled={saving} onclick={() => save(true)}>Remove password</button>
        {/if}
        <button class="btn btn-secondary" disabled={saving} onclick={() => save()}>{saving ? "Saving..." : "Save link settings"}</button>
      </div>
    {/if}
  {/if}
  {#if problem}<p class="text-xs text-[var(--color-danger)]">{problem}</p>{/if}
</section>
