<script lang="ts">
  import { untrack } from "svelte";
  import TagPickerModal from "./TagPickerModal.svelte";
  import RecentRow from "./RecentRow.svelte";
  import { cloudTagLibrary, loadTags, tagPickerStore } from "#lib/ts/tags";
  import Icon from "@iconify/svelte";
  import * as api from "#lib/ts/api";
  import type { CloudFile, CloudFolder } from "#lib/ts/api";
  import {
    cloudSortOptions,
    defaultCloudFilters,
    documentEntry,
    drawingEntry,
    fileEntry,
    folderEntry,
    matchesSearch,
    projectEntry,
    sortEntries,
    type CloudEntry,
    type CloudFilters,
    type CloudHandlers,
    type ViewMode,
  } from "#lib/ts/cloud-entries";
  import {
    app,
    cloudBreadcrumbs,
    linkedDocument,
    linkedProject,
    openCloudFolder,
    openTarget,
    refreshCloud,
    setError,
  } from "#lib/ts/state.svelte";
  import { driveSearch } from "#lib/ts/drive-search.svelte";
  import { cloudCreateItems } from "#lib/ts/page/create-items";
  import { openCloudDrawing } from "#lib/ts/drawing/open.svelte";
  import { teamIcon } from "#lib/ts/team-icons";
  import type { ShareItem } from "#lib/ts/sharing";
  import { cloudSearch } from "#lib/ts/cloud-search.svelte";
  import { cloudStars } from "#lib/ts/cloud-stars.svelte";
  import { activeCloudSpace, canChangeActiveSpace } from "#lib/ts/cloud-spaces";
  import { readStoredPreference, writeStoredPreference } from "#lib/ts/view-filters";
  import ActionMenu from "../drive/ActionMenu.svelte";
  import DriveHeader from "../drive/DriveHeader.svelte";
  import EmptyState from "../drive/EmptyState.svelte";
  import FilterBar from "../drive/FilterBar.svelte";
  import CloudTextMatches from "../search/CloudTextMatches.svelte";
  import ShareModal from "../sharing/ShareModal.svelte";
  import CloudListView from "./CloudListView.svelte";
  import CloudPreview from "./CloudPreview.svelte";
  import CloudRowCard from "./CloudRowCard.svelte";
  import SectionTitle from "../drive/SectionTitle.svelte";
  import CloudTileCard from "./CloudTileCard.svelte";

  interface Props {
    ondownloaddocument: (documentId: string, title: string) => void;
    onremovedownload: (path: string) => void;
    ondownloadfile: (fileId: string, name: string) => void;
    onopenfile: (fileId: string, name: string) => void;
    ondeletefile: (fileId: string) => void;
    onuploadfile: () => void;
    onrenamefile: (file: CloudFile) => void;
    oncloneproject: (cloudProjectId: string, name: string) => void;
    ondeleteproject: (cloudProjectId: string) => void;
    onpublishproject: (cloudProjectId: string, name: string) => void;
    ondeletedocument: (documentId: string) => void;
    onnewcloudproject: () => void;
    onnewclouddocument: () => void;
    onrenamecloudfolder: (folder: CloudFolder) => void;
    ondeletecloudfolder: (folder: CloudFolder) => void;
    onsignin: () => void;
  }

  let {
    ondownloaddocument,
    onremovedownload,
    ondownloadfile,
    onopenfile,
    ondeletefile,
    onuploadfile,
    onrenamefile,
    oncloneproject,
    ondeleteproject,
    onpublishproject,
    ondeletedocument,
    onnewcloudproject,
    onnewclouddocument,
    onrenamecloudfolder,
    ondeletecloudfolder,
    onsignin,
  }: Props = $props();

  const FILTERS_KEY = "typst-desktop-cloud-filters";
  const VIEW_MODE_KEY = "typst-desktop-cloud-view-mode";

  let filters = $state<CloudFilters>(readStoredPreference(FILTERS_KEY, defaultCloudFilters));
  let viewMode = $state<ViewMode>(readStoredPreference(VIEW_MODE_KEY, "grid"));
  let menu = $state<{ entry: CloudEntry; x: number; y: number } | null>(null);
  let sharing = $state<ShareItem | null>(null);
  let previewing = $state<{ kind: "document" | "project"; id: string; name: string } | null>(null);
  let dragging = $state<CloudEntry | null>(null);
  let dropTarget = $state<string | null>(null);
  let thumbnails = $state<Record<string, { kind: string; data: string }>>({});

  $effect(() => writeStoredPreference(FILTERS_KEY, filters));
  $effect(() => writeStoredPreference(VIEW_MODE_KEY, viewMode));

  $effect(() => {
    if (app.account) untrack(() => {
      refreshCloud();
      loadTags();
    });
  });

  const handlers: CloudHandlers = {
    openFolder: (folder) => openCloudFolder(folder.id),
    openLocal: (path) => openTarget(path),
    downloadDocument: (documentId, title) => ondownloaddocument(documentId, title),
    removeDownload: (path) => onremovedownload(path),
    deleteDocument: (documentId) => ondeletedocument(documentId),
    openDrawing: (drawing) => openCloudDrawing(drawing.id, drawing.title, drawing.role),
    cloneProject: (projectId, name) => oncloneproject(projectId, name),
    deleteProject: (projectId) => ondeleteproject(projectId),
    publishProject: (projectId, name) => onpublishproject(projectId, name),
    renameFolder: (folder) => onrenamecloudfolder(folder),
    deleteFolder: (folder) => ondeletecloudfolder(folder),
    setFolderColor: (folder, color) => changeFolderColor(folder.id, color),
    downloadFile: (fileId, name) => ondownloadfile(fileId, name),
    openFile: (fileId, name) => onopenfile(fileId, name),
    renameFile: (file) => onrenamefile(file),
    deleteFile: (fileId) => ondeletefile(fileId),
    share: (item) => (sharing = item),
    preview: (kind, id, name) => (previewing = { kind, id, name }),
    isStarred: (kind, id) => cloudStars.has(kind, id),
    toggleStar: (kind, id) => cloudStars.toggle(kind, id),
    canChangeSpace: () => showActions,
    editTags: (kind, id, name) => tagPickerStore.set({ kind: kind === "drawing" ? "document" : kind, id, name }),
  };

  const inShared = $derived(app.cloudFolder === "shared");
  const folderPath = $derived(inShared ? [] : cloudBreadcrumbs());
  const team = $derived(activeCloudSpace());
  const homeLabel = $derived(team?.name ?? "Home");
  const title = $derived(inShared ? "Shared with me" : (folderPath.at(-1)?.name ?? homeLabel));

  const showActions = $derived(!inShared && canChangeActiveSpace());
  const crumbs = $derived(
    inShared
      ? []
      : [
          { key: "", label: homeLabel, icon: team ? teamIcon(team) : "mdi:home-outline" },
          ...folderPath.map((folder) => ({ key: folder.id, label: folder.name })),
        ],
  );

  const createItems = $derived(cloudCreateItems());

  const searchingDrive = $derived(driveSearch.active && driveSearch.documentText === null && !inShared && app.account !== null);
  const shown = $derived(
    (searchingDrive ? cloudSearch.index : null) ?? {
      folders: app.cloudFolders,
      projects: app.cloudProjects,
      documents: app.cloudDocuments,
      files: app.cloudFiles,
    },
  );

  $effect(() => {
    void app.cloudSpace;
    void app.cloudFolders;
    void app.cloudDocuments;
    void app.cloudFiles;
    if (!searchingDrive) return;
    untrack(() => cloudSearch.load());
    return () => cloudSearch.clear();
  });

  async function openTextMatch(documentId: string, name: string) {
    const linked = linkedDocument(documentId);
    if (linked) await openTarget(linked.path);
    else ondownloaddocument(documentId, name);
  }

  const allEntries = $derived([
    ...shown.folders.map((folder) => folderEntry(folder, handlers)),
    ...shown.projects.map((project) => projectEntry(project, linkedProject(project.id), handlers)),
    ...shown.documents.map((document) => documentEntry(document, linkedDocument(document.id), handlers)),
    ...app.cloudDrawings.map((drawing) => drawingEntry(drawing, handlers)),
    ...shown.files.map((file) => fileEntry(file, handlers)),
  ]);

  const visibleEntries = $derived(
    sortEntries(allEntries.filter((entry) => matchesSearch(entry, driveSearch.tokens, driveSearch.text)), filters),
  );
  const containerEntries = $derived([
    ...visibleEntries.filter((entry) => entry.kind === "folder"),
    ...visibleEntries.filter((entry) => entry.kind === "project"),
  ]);
  const tileEntries = $derived(
    visibleEntries.filter((entry) => entry.kind === "document" || entry.kind === "drawing" || entry.kind === "file"),
  );

  $effect(() => {
    const pendingPaths = [
      ...app.linkedDocuments.map((linked) => linked.path),
      ...app.linkedProjects.map((linked) => linked.path),
    ];
    let cancelled = false;

    (async () => {
      for (const path of pendingPaths) {
        if (cancelled) return;
        if (untrack(() => thumbnails[path])) continue;
        try {
          const result = await api.thumbnail(path);
          if (!cancelled) thumbnails[path] = result;
        } catch {
          continue;
        }
      }
    })();

    return () => {
      cancelled = true;
    };
  });

  function thumbnailFor(entry: CloudEntry) {
    const local = entry.localPath ? thumbnails[entry.localPath] : undefined;
    if (local) return local;
    return entry.thumbnailSvg ? { kind: "svg", data: entry.thumbnailSvg } : null;
  }

  async function changeFolderColor(folderId: string, color: string | null) {
    try {
      const savedColor = await api.cloudSetFolderColor(folderId, color);
      const withColor = (folder: CloudFolder) =>
        folder.id === folderId ? { ...folder, color: savedColor } : folder;
      app.cloudFolders = app.cloudFolders.map(withColor);
      app.cloudFolderTree = app.cloudFolderTree.map(withColor);
    } catch (error) {
      setError(error);
    }
  }

  function showMenu(entry: CloudEntry, x: number, y: number) {
    menu = { entry, x, y };
  }

  function navigate(folderId: string) {
    openCloudFolder(folderId || null);
  }

  async function moveEntry(entry: CloudEntry, folderId: string | null) {
    try {
      if (entry.kind === "folder") await api.cloudMoveFolder(entry.id, folderId);
      else if (entry.kind === "project") await api.cloudMoveProject(entry.id, folderId);
      else if (entry.kind === "document" || entry.kind === "drawing") await api.cloudMoveDocument(entry.id, folderId);
      else await api.cloudMoveFile(entry.id, folderId);
      await refreshCloud();
    } catch (error) {
      setError(error);
    }
  }

  function startDrag(event: DragEvent, entry: CloudEntry) {
    dragging = entry;
    event.dataTransfer?.setData("text/plain", entry.key);
  }

  function endDrag() {
    dragging = null;
    dropTarget = null;
  }

  function allowDrop(event: DragEvent, folderId: string) {
    if (!dragging || inShared) return;
    if (dragging.kind === "folder" && dragging.id === folderId) return;
    event.preventDefault();
    dropTarget = folderId;
  }

  function leaveDrop(folderId: string) {
    if (dropTarget === folderId) dropTarget = null;
  }

  function dropOn(event: DragEvent, folderId: string) {
    event.preventDefault();
    const entry = dragging;
    endDrag();
    if (entry) moveEntry(entry, folderId === "" ? null : folderId);
  }
</script>

<div class="scroll-thin h-full overflow-y-auto bg-[var(--color-surface-muted)] px-6 py-6 lg:px-10">
  {#if !app.account}
    <EmptyState
      icon="mdi:cloud-off-outline"
      heading="Not connected"
      message="Connect a Typserif account to sync your documents and projects across devices."
    >
      <button
        class="btn btn-primary"
        onclick={onsignin}
      >
        Sign in
      </button>
    </EmptyState>
  {:else}
    {#snippet controls()}
      <FilterBar bind:filters bind:viewMode sortOptions={cloudSortOptions} />
    {/snippet}

    <DriveHeader
      {title}
      {crumbs}
      {showActions}
      loading={app.cloudLoading}
      {dropTarget}
      uploadLabel="Upload"
      {createItems}
      importItems={[]}
      {controls}
      onnavigate={navigate}
      ondragovercrumb={allowDrop}
      ondragleavecrumb={leaveDrop}
      ondropcrumb={dropOn}
      onupload={onuploadfile}
    />

    {#if app.cloudOffline}
      <div class="mb-4 flex items-center gap-2 rounded-lg border border-[var(--color-warning)]/30 bg-[var(--color-warning)]/10 px-3 py-2 text-xs text-[var(--color-ink)]">
        <Icon icon="ph:wifi-slash" class="text-sm text-[var(--color-warning)]" />
        Offline. Showing the last synced data.
      </div>
    {/if}

    {#if searchingDrive && cloudSearch.incomplete}
      <p class="mb-4 text-xs text-[var(--color-ink-muted)]">Some folders could not be read, so results may be missing.</p>
    {/if}

    {#if app.account && app.cloudFolder === null && !driveSearch.active}
      <RecentRow {handlers} />
    {/if}

    {#if driveSearch.documentText !== null}
      <CloudTextMatches query={driveSearch.documentText} sharedOnly={inShared} onopen={openTextMatch} />
    {:else if visibleEntries.length === 0 && (app.cloudLoading || (searchingDrive && cloudSearch.loading))}
      <div class="flex min-h-[45vh] items-center justify-center text-[var(--color-ink-muted)]">
        <Icon icon="ph:circle-notch" class="animate-spin text-2xl" />
      </div>
    {:else if allEntries.length === 0 && inShared}
      <EmptyState
        icon="mdi:account-multiple-outline"
        heading="Nothing shared yet"
        message="Documents and projects other people share with you will appear here."
      />
    {:else if allEntries.length === 0}
      <EmptyState
        icon={app.cloudFolder === null ? "mdi:text-box-plus-outline" : "mdi:folder-open-outline"}
        heading={app.cloudFolder === null ? "Start your first document" : "This folder is empty"}
        message="Create a document, project or folder, or upload images and fonts to use in your Typst files."
      >
        <button
          class="btn btn-primary"
          onclick={onnewclouddocument}
        >
          New document
        </button>
        <button
          class="btn btn-secondary"
          onclick={onnewcloudproject}
        >
          New project
        </button>
      </EmptyState>
    {:else if visibleEntries.length === 0}
      <EmptyState icon="mdi:magnify-remove-outline" heading="No matches" message="Nothing here matches your search." />
    {:else if viewMode === "list"}
      <CloudListView
        entries={[...containerEntries, ...tileEntries]}
        {dropTarget}
        canDrop={!inShared}
        onmenu={showMenu}
        ondragstart={startDrag}
        ondragend={endDrag}
        ondragover={allowDrop}
        ondragleave={leaveDrop}
        ondrop={dropOn}
      />
    {:else}
      {#if containerEntries.length > 0}
        <section class="mb-8">
          <SectionTitle title="Folders & projects" />
          <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4">
            {#each containerEntries as entry (entry.key)}
              <CloudRowCard
                {entry}
                dropActive={dropTarget === entry.id && entry.kind === "folder"}
                canDrop={!inShared}
                onmenu={showMenu}
                ondragstart={startDrag}
                ondragend={endDrag}
                ondragover={allowDrop}
                ondragleave={leaveDrop}
                ondrop={dropOn}
              />
            {/each}
          </div>
        </section>
      {/if}

      {#if tileEntries.length > 0}
        <section>
          <SectionTitle title="Files" />
          <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 md:grid-cols-3 xl:grid-cols-4 2xl:grid-cols-5">
            {#each tileEntries as entry (entry.key)}
              <CloudTileCard
                {entry}
                thumbnail={thumbnailFor(entry)}
                onmenu={showMenu}
                ondragstart={startDrag}
                ondragend={endDrag}
              />
            {/each}
          </div>
        </section>
      {/if}
    {/if}
  {/if}
</div>

{#if menu}
  <ActionMenu
    actions={menu.entry.actions}
    x={menu.x}
    y={menu.y}
    color={menu.entry.color}
    onsetcolor={menu.entry.setColor}
    onclose={() => (menu = null)}
  />
{/if}

{#if sharing}
  <ShareModal item={sharing} onclose={() => (sharing = null)} />
{/if}

{#if previewing}
  <CloudPreview item={previewing} onclose={() => (previewing = null)} />
{/if}

{#if $tagPickerStore}
  <TagPickerModal target={$tagPickerStore} library={cloudTagLibrary} onclose={() => tagPickerStore.set(null)} />
{/if}
