<script lang="ts">
  import { onMount } from "svelte";
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import * as api from "#lib/ts/api";
  import Modal from "../Modal.svelte";
  import PersonRow from "./PersonRow.svelte";
  import ShareLink from "./ShareLink.svelte";
  import SharePeople from "./SharePeople.svelte";
  import { app } from "#lib/ts/state.svelte";
  import { fetchShareInfo, itemUrl, type ShareInfo, type ShareItem } from "#lib/ts/sharing";

  let { item, onclose }: { item: ShareItem; onclose: () => void } = $props();

  const teamRoles: Record<string, string> = { owner: "Team owner", admin: "Team admin", member: "Editor", viewer: "Viewer" };

  let info = $state<ShareInfo | null>(null);
  let problem = $state("");
  let copied = $state(false);

  const canManage = $derived(info?.can_manage ?? info?.is_owner ?? false);
  const url = $derived(itemUrl(app.settings?.server_url ?? "", item));

  async function copyLink() {
    if (!url) return;
    try {
      await writeText(url);
      copied = true;
      setTimeout(() => (copied = false), 2000);
    } catch (error) {
      problem = api.errorMessage(error);
    }
  }

  onMount(async () => {
    try {
      info = await fetchShareInfo(item);
    } catch (error) {
      problem = api.errorMessage(error);
    }
  });
</script>

<Modal title={`Share ${item.name}`} icon="ph:share-network" width="max-w-lg" {onclose}>
  <div class="flex flex-col gap-5">
    {#if problem}<p class="text-xs text-[var(--color-danger)]">{problem}</p>{/if}
    {#if info}
      {#if item.kind === "folder"}
        <p class="text-xs text-[var(--color-ink-muted)]">People get access to everything inside this folder.</p>
      {/if}
      <SharePeople {item} {canManage} owner={info.owner ?? null} />
      {#if info.pending_transfer}
        <p class="text-xs text-[var(--color-ink-muted)]">Waiting for {info.pending_transfer.to_username} to accept ownership.</p>
      {/if}
      {#if info.team && info.team.members.length > 0}
        <section>
          <h3 class="section-label pb-1">Members of {info.team.team_name}</h3>
          {#each info.team.members as member (member.user_id)}
            <PersonRow name={member.username} email={member.email}>
              <span class="text-xs text-[var(--color-ink-muted)]">{teamRoles[member.team_role] ?? member.team_role}</span>
            </PersonRow>
          {/each}
        </section>
      {/if}
      {#if item.kind !== "folder"}
        <ShareLink {item} {canManage} />
      {/if}
    {:else if !problem}
      <p class="text-xs text-[var(--color-ink-muted)]">Loading...</p>
    {/if}
  </div>

  {#snippet footer()}
    {#if url}
      <button class="btn btn-ghost mr-auto" onclick={copyLink}>{copied ? "Link copied" : "Copy link"}</button>
    {/if}
    <button class="btn btn-primary" onclick={onclose}>Done</button>
  {/snippet}
</Modal>
