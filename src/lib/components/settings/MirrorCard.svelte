<script lang="ts">
  import Icon from "@iconify/svelte";
  import { onMount } from "svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import ToggleSwitch from "./ToggleSwitch.svelte";
  import FolderPickerModal from "../local/FolderPickerModal.svelte";
  import { app, refreshEntries, setError } from "#lib/ts/state.svelte";
  import {
    DEFAULT_MIRROR_FOLDER,
    describeReport,
    mirrorStatus,
    onMirrorFinished,
    runMirrorNow,
    setMirrorFolder,
    type MirrorStatus,
  } from "#lib/ts/mirror";

  let status = $state<MirrorStatus | null>(null);
  let folder = $state(DEFAULT_MIRROR_FOLDER);
  let busy = $state(false);
  let picking = $state(false);

  const enabled = $derived(status?.folder !== null && status?.folder !== undefined);

  async function load() {
    status = await mirrorStatus().catch(() => null);
    app.mirrorFolder = status?.folder ?? null;
    if (status?.folder) folder = status.folder;
  }

  async function change(action: () => Promise<unknown>) {
    busy = true;
    try {
      await action();
    } catch (error) {
      setError(error);
    }
    await load();
    busy = false;
  }

  function toggle(on: boolean) {
    change(async () => {
      await setMirrorFolder(on ? folder : null);
      if (on) await runMirrorNow();
      await refreshEntries();
    });
  }

  function saveFolder() {
    if (!enabled || folder.trim() === status?.folder) return;
    change(async () => {
      await setMirrorFolder(folder);
      await refreshEntries();
    });
  }

  function pickFolder(chosen: string) {
    picking = false;
    if (!chosen) return;
    folder = chosen;
    saveFolder();
  }

  onMount(() => {
    load();
    const stop = onMirrorFinished(() => {
      load();
      refreshEntries();
    });
    return () => {
      stop.then((unlisten) => unlisten());
    };
  });
</script>

<SettingsCard title="Sync folder">
  <SettingsRow
    label="Keep a folder in sync with Typserif"
    description="Your documents, projects and drawings are kept in this workspace folder in the same folders as the web drive. Team spaces go in Teams and items shared with you in Shared with me. Renames, moves and deletions are copied both ways. Things deleted on the web go to the hidden .typserif-trash folder here, and things deleted here go to the trash on the web. Do the same on each device to keep them all in step."
  >
    <ToggleSwitch label="Keep a folder in sync with Typserif" checked={enabled} disabled={busy || !app.account} onchange={toggle} />
  </SettingsRow>
  <SettingsRow label="Folder" description="Any folder inside the workspace, such as Typserif or Writing/Cloud. It is created when needed." stacked>
    <div class="flex w-full flex-col gap-1">
      <div class="flex w-full gap-2">
        <input class="field min-w-0 flex-1" bind:value={folder} onblur={saveFolder} placeholder={DEFAULT_MIRROR_FOLDER} />
        <button class="btn btn-secondary" disabled={busy} onclick={() => (picking = true)}>
          <Icon icon="ph:folder-open" /> Choose
        </button>
        <button class="btn btn-secondary" disabled={!enabled || busy || status?.running} onclick={() => change(runMirrorNow)}>
          <Icon icon={busy || status?.running ? "ph:circle-notch" : "ph:arrows-clockwise"} class={busy || status?.running ? "animate-spin" : ""} />
          Sync now
        </button>
      </div>
      {#if status?.last_report}
        <p class="mt-1 text-[11px] text-[var(--color-ink-muted)]">
          Last sync {new Date(status.last_run_at ?? "").toLocaleString()}: {describeReport(status.last_report)}.
        </p>
        {#each status.last_report.problems.slice(0, 5) as problem (problem)}
          <p class="text-[11px] text-[var(--color-danger)]">{problem}</p>
        {/each}
      {/if}
    </div>
  </SettingsRow>
</SettingsCard>

{#if picking}
  <FolderPickerModal
    title="Choose the sync folder"
    icon="mdi:folder-sync"
    confirmLabel="Use this folder"
    start={status?.folder ?? ""}
    allowStart
    allowRoot={false}
    onpick={pickFolder}
    onclose={() => (picking = false)}
  />
{/if}
