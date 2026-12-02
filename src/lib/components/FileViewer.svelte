<script lang="ts">
  import { untrack } from "svelte";
  import { matchesSearch, type SearchItem, type SearchState } from "#lib/ts/search-filters";
  import Icon from "@iconify/svelte";
  import type { CreateOption } from "#lib/ts/menu-actions";
  import { localActions } from "#lib/ts/local-actions";
  import * as api from "#lib/ts/api";
  import type { BrowseEntry } from "#lib/ts/api";
  import TextMatches from "./search/TextMatches.svelte";
  import { driveSearch } from "#lib/ts/drive-search.svelte";
  import { library } from "#lib/ts/library.svelte";
  import ActionMenu from "./drive/ActionMenu.svelte";
  import DriveHeader from "./drive/DriveHeader.svelte";
  import EmptyState from "./drive/EmptyState.svelte";
  import FilterBar from "./drive/FilterBar.svelte";
  import SectionTitle from "./drive/SectionTitle.svelte";
  import LocalFolderCard from "./local/LocalFolderCard.svelte";
  import LocalListView from "./local/LocalListView.svelte";
  import LocalTileCard from "./local/LocalTileCard.svelte";
  import { isContainer } from "#lib/ts/local-entries";
  import {
    allSortOptions,
    defaultViewFilters,
    readStoredPreference,
    sortByFilters,
    writeStoredPreference,
    type ViewFilters,
    type ViewMode,
  } from "#lib/ts/view-filters";
  import {
    app,
    breadcrumbs,
    browseTo,
    openTarget,
    refreshEntries,
    setError,
    shortcutForPath,
  } from "#lib/ts/state.svelte";

  interface Props {
    onnewfolder: () => void;
    onnewproject: () => void;
    onnewfromtemplate: () => void;
    onnewdocument: () => void;
    onupload: () => void;
    onconvert: () => void;
    onrename: (entry: BrowseEntry) => void;
    ondelete: (entry: BrowseEntry) => void;
    onlink: (entry: BrowseEntry) => void;
    onsavetocloud: (entry: BrowseEntry) => void;
    oninstallpackage: (entry: BrowseEntry) => void;
    ongit: (entry: BrowseEntry) => void;
    onimportgit: () => void;
    onimportzip: () => void;
    onviewfile: (paths: string[], index: number) => void;
  }

  let {
    onnewfolder,
    onnewproject,
    onnewfromtemplate,
    onnewdocument,
    onupload,
    onconvert,
    onrename,
    ondelete,
    onlink,
    onsavetocloud,
    oninstallpackage,
    ongit,
    onimportgit,
    onimportzip,
    onviewfile,
  }: Props = $props();

  const FILTERS_KEY = "typst-desktop-local-filters";
  const VIEW_MODE_KEY = "typst-desktop-local-view-mode";

  const MENU_WIDTH = 208;

  let menu = $state<{ entry: BrowseEntry; x: number; y: number } | null>(null);
  let nestedEntries = $state<BrowseEntry[] | null>(null);
  let filters = $state<ViewFilters>(readStoredPreference(FILTERS_KEY, defaultViewFilters));
  let viewMode = $state<ViewMode>(readStoredPreference(VIEW_MODE_KEY, "grid"));

  $effect(() => writeStoredPreference(FILTERS_KEY, filters));
  $effect(() => writeStoredPreference(VIEW_MODE_KEY, viewMode));

  const MAX_SEARCH_THUMBNAILS = 60;
  const searching = $derived(driveSearch.active);
  const searchedEntries = $derived(searching ? (nestedEntries ?? app.entries) : app.entries);

  $effect(() => {
    app.entries;
    const folder = app.currentDir;
    if (!searching) {
      nestedEntries = null;
      return;
    }
    let cancelled = false;
    api.searchEntries(folder).then(
      (found) => {
        if (!cancelled) nestedEntries = found;
      },
      (error) => {
        if (!cancelled) setError(error);
      },
    );
    return () => {
      cancelled = true;
    };
  });

  function parentLabel(entry: BrowseEntry) {
    if (!searching) return "";
    const base = app.currentDir ? `${app.currentDir}/` : "";
    const relative = entry.path.slice(base.length);
    return relative.includes("/") ? `In ${relative.slice(0, relative.lastIndexOf("/"))}` : "";
  }

  function openContextMenu(event: MouseEvent, entry: BrowseEntry) {
    event.preventDefault();
    event.stopPropagation();
    menu = { entry, x: event.clientX, y: event.clientY };
  }

  function toggleMenu(event: MouseEvent, entry: BrowseEntry) {
    event.stopPropagation();
    if (menu?.entry.path === entry.path) {
      menu = null;
      return;
    }
    const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
    menu = { entry, x: bounds.right - MENU_WIDTH, y: bounds.bottom + 4 };
  }

  function actionsFor(entry: BrowseEntry) {
    return localActions(entry, {
      signedIn: Boolean(app.account),
      open: activate,
      uploadProject: onlink,
      saveDocument: onsavetocloud,
      installPackage: oninstallpackage,
      openGit: ongit,
      rename: onrename,
      remove: ondelete,
    });
  }

  const createOptions: CreateOption[] = [
    { label: "Project", description: "Multi-file workspace", icon: "mdi:folder-star", color: "text-indigo-500", run: () => onnewproject() },
    { label: "From template", description: "Start from a Typst Universe template", icon: "mdi:view-grid-plus-outline", color: "text-sky-500", run: () => onnewfromtemplate() },
    { label: "Folder", description: "Organize your files", icon: "mdi:folder-plus", color: "text-yellow-500", run: () => onnewfolder() },
    { label: "Convert to Typst", description: "From Word, LaTeX, Markdown or HTML", icon: "mdi:file-import", color: "text-purple-500", run: () => onconvert() },
    { label: "From ZIP", description: "Project from a .zip archive", icon: "mdi:folder-zip-outline", color: "text-amber-500", run: () => onimportzip() },
    { label: "From Git", description: "Import and sync a repository", icon: "mdi:git", color: "text-orange-500", run: () => onimportgit() },
  ];

  const trail = $derived(breadcrumbs());
  const headerTitle = $derived(trail.at(-1)?.name ?? "Workspace");
  const inShortcut = $derived(shortcutForPath(app.currentDir) !== null);
  const crumbs = $derived([
    ...(inShortcut ? [] : [{ key: "", label: "Workspace", icon: "mdi:home-outline" }]),
    ...trail.map((folder, index) => ({
      key: folder.path,
      label: folder.name,
      icon: inShortcut && index === 0 ? "mdi:folder-outline" : undefined,
    })),
  ]);

  function searchItem(entry: BrowseEntry): SearchItem {
    const states: SearchState[] = ["device"];
    if (entry.cloud_project_id || entry.cloud_linked) states.push("cloud");
    if (entry.sync_state === "pending") states.push("pending");
    return { name: entry.name, kind: entry.kind, modified: entry.modified, size: entry.size, states };
  }

  const visibleEntries = $derived(
    sortByFilters(
      searchedEntries.filter((entry) => matchesSearch(searchItem(entry), driveSearch.tokens, driveSearch.text, "local")),
      filters,
      (entry) => entry,
    ),
  );
  const visibleContainers = $derived(visibleEntries.filter(isContainer));
  const visibleDocuments = $derived(visibleEntries.filter((entry) => !isContainer(entry)));

  let thumbs = $state<Record<string, { kind: string; data: string }>>({});

  $effect(() => {
    const shown = searching ? visibleDocuments.slice(0, MAX_SEARCH_THUMBNAILS) : visibleDocuments;
    const pending = shown.map((entry) => entry.path);
    let cancelled = false;

    (async () => {
      for (const path of pending) {
        if (cancelled) return;
        if (untrack(() => thumbs[path])) continue;
        try {
          const result = await api.thumbnail(path);
          if (!cancelled) thumbs[path] = result;
        } catch {
          continue;
        }
      }
    })();

    return () => {
      cancelled = true;
    };
  });

  const viewablePaths = $derived(
    visibleEntries
      .filter((entry) => entry.kind === "file" && api.isViewablePath(entry.path))
      .map((entry) => entry.path),
  );

  function viewFile(path: string) {
    onviewfile(viewablePaths, viewablePaths.indexOf(path));
  }

  let dragging = $state<string | null>(null);
  let dropTarget = $state<string | null>(null);

  async function moveTo(source: string, destination: string) {
    if (source === destination) return;
    const parent = source.includes("/") ? source.slice(0, source.lastIndexOf("/")) : "";
    if (parent === destination) return;
    try {
      library.moved(source, await api.moveEntry(source, destination));
      await refreshEntries();
    } catch (error) {
      setError(error);
    }
  }

  function startDrag(event: DragEvent, path: string) {
    dragging = path;
    event.dataTransfer?.setData("text/plain", path);
  }

  function endDrag() {
    dragging = null;
    dropTarget = null;
  }

  function allowDrop(event: DragEvent, path: string) {
    if (!dragging) return;
    event.preventDefault();
    dropTarget = path;
  }

  function leaveDrop(path: string) {
    if (dropTarget === path) dropTarget = null;
  }

  function handleDrop(event: DragEvent, destination: string) {
    event.preventDefault();
    const source = dragging ?? event.dataTransfer?.getData("text/plain");
    dragging = null;
    dropTarget = null;
    if (source) moveTo(source, destination);
  }

  async function changeFolderColor(entry: BrowseEntry, color: string | null) {
    if (color === entry.color) return;
    try {
      await api.setFolderColor(entry.path, color);
      await refreshEntries();
    } catch (error) {
      setError(error);
    }
  }

  function colorSetterFor(entry: BrowseEntry) {
    if (entry.kind !== "folder") return null;
    return (color: string | null) => changeFolderColor(entry, color);
  }

  function activate(entry: BrowseEntry) {
    if (entry.kind === "folder") {
      browseTo(entry.path);
    } else if (entry.kind === "project" || entry.kind === "document") {
      openTarget(entry.path);
    } else if (api.isViewablePath(entry.path)) {
      viewFile(entry.path);
    }
  }
</script>

{#snippet actions(entry: BrowseEntry)}
  <button
    class="icon-btn"
    aria-label="Actions for {entry.name}"
    aria-haspopup="menu"
    aria-expanded={menu?.entry.path === entry.path}
    onclick={(event) => toggleMenu(event, entry)}
    onkeydown={(event) => event.stopPropagation()}
  >
    <Icon icon="mdi:dots-vertical" class="text-lg" />
  </button>
{/snippet}

{#snippet controls()}
  <FilterBar bind:filters bind:viewMode sortOptions={allSortOptions} />
{/snippet}

<div
  class="scroll-thin h-full overflow-y-auto bg-[var(--color-surface-muted)] px-6 py-6 lg:px-10"
  role="presentation"
  oncontextmenu={(event) => event.preventDefault()}
>
  <DriveHeader
    title={headerTitle}
    {crumbs}
    {dropTarget}
    uploadLabel="Import"
    {createOptions}
    controls={driveSearch.documentText === null ? controls : undefined}
    onnavigate={browseTo}
    ondragovercrumb={allowDrop}
    ondragleavecrumb={leaveDrop}
    ondropcrumb={handleDrop}
    {onnewdocument}
    {onupload}
  />

  {#if driveSearch.documentText !== null}
    <TextMatches query={driveSearch.documentText} />
  {:else if app.entries.length === 0}
    <EmptyState
      icon={app.currentDir === "" ? "mdi:text-box-plus-outline" : "mdi:folder-open-outline"}
      heading={app.currentDir === "" ? "Start your first document" : "This folder is empty"}
      message="Create a document, project or folder, or import files to use in your Typst documents."
    >
      <button class="btn btn-primary" onclick={onnewdocument}>New document</button>
      <button class="btn btn-secondary" onclick={onnewproject}>New project</button>
      <button class="btn btn-secondary" onclick={onnewfromtemplate}>From template</button>
    </EmptyState>
  {:else if visibleEntries.length === 0}
    <EmptyState icon="mdi:magnify-remove-outline" heading="No matches" message="Nothing here matches your search." />
  {:else if viewMode === "list"}
    <LocalListView
      entries={visibleEntries}
      {dropTarget}
      {actions}
      onactivate={activate}
      oncontextmenu={openContextMenu}
      ondragstart={startDrag}
      ondragend={endDrag}
      ondragover={allowDrop}
      ondragleave={leaveDrop}
      ondrop={handleDrop}
    />
  {:else}
    {#if visibleContainers.length > 0}
      <section class="mb-8">
        <SectionTitle title="Folders & projects" />
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 2xl:grid-cols-4">
          {#each visibleContainers as entry (entry.path)}
            <LocalFolderCard
              {entry}
              location={parentLabel(entry)}
              dropActive={dropTarget === entry.path}
              {actions}
              onactivate={activate}
              oncontextmenu={openContextMenu}
              ondragstart={startDrag}
              ondragend={endDrag}
              ondragover={allowDrop}
              ondragleave={leaveDrop}
              ondrop={handleDrop}
            />
          {/each}
        </div>
      </section>
    {/if}

    {#if visibleDocuments.length > 0}
      <section>
        <SectionTitle title="Files" />
        <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 md:grid-cols-3 xl:grid-cols-4 2xl:grid-cols-5">
          {#each visibleDocuments as entry (entry.path)}
            <LocalTileCard
              {entry}
              location={parentLabel(entry)}
              thumbnail={thumbs[entry.path] ?? null}
              {actions}
              onactivate={activate}
              oncontextmenu={openContextMenu}
              ondragstart={startDrag}
              ondragend={endDrag}
            />
          {/each}
        </div>
      </section>
    {/if}
  {/if}
</div>

{#if menu}
  {@const { entry, x, y } = menu}
  {#key menu}
    <ActionMenu
      actions={actionsFor(entry)}
      {x}
      {y}
      color={entry.color}
      onsetcolor={colorSetterFor(entry)}
      onclose={() => (menu = null)}
    />
  {/key}
{/if}
