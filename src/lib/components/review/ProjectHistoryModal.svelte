<script lang="ts">
  import { onMount } from "svelte";
  import { get } from "svelte/store";
  import Icon from "@iconify/svelte";
  import ConfirmModal from "#lib/components/ConfirmModal.svelte";
  import PromptModal from "#lib/components/PromptModal.svelte";
  import VersionTimeline from "./VersionTimeline.svelte";
  import VersionDiffView from "./VersionDiffView.svelte";
  import PersonAvatar from "./PersonAvatar.svelte";
  import { reviewSessionStore } from "#lib/ts/review/session";
  import { diffLines, summarize } from "#lib/ts/review/line-diff";
  import { versionDay, versionKindLabels, versionTime } from "#lib/ts/review/versions";
  import {
    fetchCurrentFiles,
    fetchProjectVersions,
    fetchVersionFiles,
    renameProjectVersion,
    restoreProjectVersion,
    type ProjectVersion,
    type SnapshotFile,
  } from "#lib/ts/review/project-versions";
  import { compareSnapshots, isTextChange } from "#lib/ts/review/project-diff";
  import * as api from "#lib/ts/api";
  import FileChangeList from "./FileChangeList.svelte";
  import BinaryChangeNotice from "./BinaryChangeNotice.svelte";

  type CompareTarget = "previous" | "current";

  let { title, onClose }: { title: string; onClose: () => void } = $props();

  const session = get(reviewSessionStore)!;
  const projectId = session.scope.id;
  const canEdit = session.role === "owner" || session.role === "editor";

  let versions = $state<ProjectVersion[]>([]);
  let selected = $state<ProjectVersion | null>(null);
  let compareTarget = $state<CompareTarget>("previous");
  let selectedFiles = $state<SnapshotFile[]>([]);
  let otherFiles = $state<SnapshotFile[]>([]);
  let selectedPath = $state<string | null>(null);
  let showUnchanged = $state(false);
  let loading = $state(true);
  let filesLoading = $state(false);
  let errorMessage = $state("");
  let confirmRestore = $state(false);
  let renaming = $state(false);
  let busy = $state(false);

  const versionFiles = new Map<string, SnapshotFile[]>();
  let currentFiles: SnapshotFile[] | null = null;

  let previousVersion = $derived.by(() => {
    if (!selected) return null;
    const index = versions.findIndex((version) => version.id === selected!.id);
    return index >= 0 ? versions[index + 1] ?? null : null;
  });

  let changes = $derived(compareTarget === "current" ? compareSnapshots(selectedFiles, otherFiles) : compareSnapshots(otherFiles, selectedFiles));
  let changedCount = $derived(changes.filter((change) => change.status !== "unchanged").length);
  let selectedChange = $derived(changes.find((change) => change.path === selectedPath) ?? changes.find((change) => change.status !== "unchanged") ?? null);
  let diff = $derived(selectedChange && isTextChange(selectedChange) ? diffLines(selectedChange.before?.text ?? "", selectedChange.after?.text ?? "") : []);
  let changeSummary = $derived(summarize(diff));

  async function filesOf(version: ProjectVersion) {
    const cached = versionFiles.get(version.id);
    if (cached) return cached;
    const files = await fetchVersionFiles(projectId, version.id);
    versionFiles.set(version.id, files);
    return files;
  }

  async function loadCurrentFiles() {
    currentFiles ??= await fetchCurrentFiles(projectId);
    return currentFiles;
  }

  async function loadComparison(version: ProjectVersion, target: CompareTarget, previous: ProjectVersion | null) {
    filesLoading = true;
    try {
      const [files, compared] = await Promise.all([
        filesOf(version),
        target === "current" ? loadCurrentFiles() : previous ? filesOf(previous) : Promise.resolve([])
      ]);
      if (selected?.id !== version.id || compareTarget !== target) return;
      selectedFiles = files;
      otherFiles = compared;
    } catch (err) {
      errorMessage = api.errorMessage(err);
    }
    filesLoading = false;
  }

  $effect(() => {
    if (selected) loadComparison(selected, compareTarget, previousVersion);
  });

  async function load() {
    loading = true;
    errorMessage = "";
    try {
      versions = await fetchProjectVersions(projectId);
      selected = versions.find((version) => version.id === selected?.id) ?? versions[0] ?? null;
    } catch (err) {
      errorMessage = api.errorMessage(err);
    }
    loading = false;
  }

  function selectVersion(version: ProjectVersion) {
    selected = version;
    selectedPath = null;
  }

  async function submitRename(label: string) {
    renaming = false;
    if (!selected) return;
    try {
      await renameProjectVersion(projectId, selected.id, label);
      await load();
    } catch (err) {
      errorMessage = api.errorMessage(err);
    }
  }

  async function restoreSelected() {
    confirmRestore = false;
    if (!selected) return;
    busy = true;
    try {
      await restoreProjectVersion(projectId, selected.id);
      onClose();
    } catch (err) {
      errorMessage = api.errorMessage(err);
    }
    busy = false;
  }

  function handleKey(event: KeyboardEvent) {
    if (event.key === "Escape" && !confirmRestore && !renaming) onClose();
  }

  onMount(load);
</script>

<svelte:window onkeydown={handleKey} />

<div class="fixed inset-0 z-50 flex flex-col bg-[var(--color-surface-muted)]">
  <header class="flex items-center gap-3 border-b border-[var(--color-line)] bg-[var(--color-surface)] px-4 py-2">
    <button
      onclick={onClose}
      class="icon-btn icon-btn-sm"
      title="Back to the editor"
      aria-label="Back to the editor"
    >
      <Icon icon="ph:arrow-left" class="text-lg" />
    </button>
    <div class="min-w-0">
      <p class="section-label">Version history</p>
      <h1 class="truncate text-sm font-semibold">{title}</h1>
    </div>
    <div class="ml-auto flex items-center gap-2">
      {#if selected && canEdit}
        <button
          onclick={() => (renaming = true)}
          class="btn btn-secondary"
        >
          <Icon icon="ph:tag" class="text-sm" />
          {selected.label ? "Rename" : "Name this version"}
        </button>
        <button
          onclick={() => (confirmRestore = true)}
          disabled={busy}
          class="btn btn-primary"
        >
          <Icon icon={busy ? "ph:circle-notch" : "ph:arrow-counter-clockwise"} class="text-sm {busy ? 'animate-spin' : ''}" />
          Restore this version
        </button>
      {/if}
    </div>
  </header>

  {#if errorMessage}
    <div class="border-b border-[var(--color-danger)]/30 bg-[var(--color-danger)]/10 px-4 py-2 text-xs text-[var(--color-danger)]">{errorMessage}</div>
  {/if}

  <div class="flex min-h-0 flex-1">
    {#if selected}
      <aside class="w-60 shrink-0 border-r border-[var(--color-line)] bg-[var(--color-surface)]">
        <FileChangeList {changes} selectedPath={selectedChange?.path ?? null} onSelect={(path) => (selectedPath = path)} />
      </aside>
    {/if}
    <main class="scroll-thin min-h-0 flex-1 overflow-y-auto p-5">
      {#if loading}
        <p class="flex items-center gap-2 text-sm text-[var(--color-ink-muted)]"><Icon icon="ph:circle-notch" class="animate-spin" /> Loading history...</p>
      {:else if !selected}
        <div class="flex h-full flex-col items-center justify-center gap-2 text-center text-[var(--color-ink-muted)]">
          <Icon icon="ph:clock-counter-clockwise" class="text-5xl opacity-50" />
          <p class="text-sm font-medium text-[var(--color-ink)]">No versions yet</p>
          <p class="max-w-sm text-xs">A snapshot of the whole project is saved when someone leaves after making changes, or when you save a version.</p>
        </div>
      {:else}
        <div class="mb-4 flex flex-wrap items-center gap-3">
          <div class="flex -space-x-1.5">
            {#each selected.editors as editor (editor.id)}
              <PersonAvatar person={editor} sizeClass="h-8 w-8" textClass="text-xs" />
            {/each}
          </div>
          <div class="min-w-0">
            <p class="text-sm font-semibold">{selected.label ?? `${versionKindLabels[selected.kind]} version`}</p>
            <p class="text-xs text-[var(--color-ink-muted)]">
              {versionDay(selected)} at {versionTime(selected)} · {changedCount} {changedCount === 1 ? "file" : "files"} changed · Edited by {selected.editors.map((editor) => editor.name).join(", ") || "unknown"}
            </p>
          </div>
          <div class="ml-auto flex items-center gap-3">
            <select
              bind:value={compareTarget}
              aria-label="Compare with"
              class="field field-sm w-auto"
            >
              <option value="previous">Changes in this version</option>
              <option value="current">Compare with current project</option>
            </select>
            <label class="flex items-center gap-1.5 text-xs text-[var(--color-ink-muted)]">
              <input type="checkbox" bind:checked={showUnchanged} />
              Show all lines
            </label>
          </div>
        </div>
        {#if filesLoading}
          <p class="flex items-center gap-2 text-sm text-[var(--color-ink-muted)]"><Icon icon="ph:circle-notch" class="animate-spin" /> Loading files...</p>
        {:else if !selectedChange}
          <p class="text-sm text-[var(--color-ink-muted)]">No files changed in this version.</p>
        {:else}
          <p class="mb-2 flex items-center gap-3 text-xs font-semibold">
            <span class="truncate font-mono">{selectedChange.path}</span>
            {#if isTextChange(selectedChange)}
              <span class="text-emerald-600">+{changeSummary.added}</span>
              <span class="text-rose-600">-{changeSummary.removed}</span>
            {/if}
          </p>
          {#if isTextChange(selectedChange)}
            <VersionDiffView lines={diff} {showUnchanged} />
          {:else}
            <BinaryChangeNotice change={selectedChange} />
          {/if}
        {/if}
      {/if}
    </main>

    <aside class="w-80 shrink-0 border-l border-[var(--color-line)] bg-[var(--color-surface)]">
      <VersionTimeline {versions} selectedId={selected?.id ?? null} onSelect={selectVersion} />
    </aside>
  </div>
</div>

{#if confirmRestore && selected}
  <ConfirmModal
    title="Restore this version"
    message="The whole project will be replaced with this version for everyone. Your local changes are synced and the current project is saved as a version first, so you can undo this from history."
    confirmLabel="Restore"
    onconfirm={restoreSelected}
    onclose={() => (confirmRestore = false)}
  />
{/if}

{#if renaming && selected}
  <PromptModal
    title="Name this version"
    label="Version name"
    icon="ph:tag"
    value={selected.label ?? ""}
    confirmLabel="Save"
    onsubmit={submitRename}
    onclose={() => (renaming = false)}
  />
{/if}
