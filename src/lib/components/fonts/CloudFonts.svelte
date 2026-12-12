<script lang="ts">
  import Icon from "@iconify/svelte";
  import { onMount } from "svelte";
  import { app, setError, setStatus } from "#lib/ts/state.svelte";
  import GoogleFontSearch from "./GoogleFontSearch.svelte";
  import {
    downloadCloudFont,
    fetchCloudFonts,
    googleFontsEnabled,
    importGoogleFamily,
    PERSONAL_LIBRARY,
    removeCloudFamily,
    searchGoogleFonts,
    styleLabel,
    type CloudFontFamily,
    type CloudFontLibrary,
    type GoogleFamily,
  } from "#lib/ts/fonts-library";

  let { ondownloaded }: { ondownloaded: () => void } = $props();

  let libraryId = $state(PERSONAL_LIBRARY);
  let library = $state<CloudFontLibrary | null>(null);
  let googleEnabled = $state(false);
  let busy = $state<string | null>(null);

  const libraries = $derived([{ id: PERSONAL_LIBRARY, name: "My fonts" }, ...app.cloudSpaces.map((space) => ({ id: space.id, name: space.name }))]);

  async function load() {
    library = null;
    library = await fetchCloudFonts(libraryId).catch((error) => {
      setError(error);
      return { can_edit: false, families: [] };
    });
  }

  async function act(id: string, action: () => Promise<void>) {
    busy = id;
    try {
      await action();
    } catch (error) {
      setError(error);
    }
    busy = null;
  }

  function download(family: CloudFontFamily) {
    act(family.id, async () => {
      for (const file of family.files.filter((entry) => !entry.missing)) await downloadCloudFont(file.id, file.file_name);
      setStatus(`Downloaded ${family.family} to this device`);
      ondownloaded();
    });
  }

  function remove(family: CloudFontFamily) {
    act(family.id, async () => {
      await removeCloudFamily(libraryId, family.id);
      await load();
    });
  }

  async function addGoogle(family: GoogleFamily) {
    await importGoogleFamily(libraryId, family.family);
    setStatus(`Added ${family.family} to the cloud library`);
    await load();
  }

  onMount(async () => {
    googleEnabled = await googleFontsEnabled();
    await load();
  });
</script>

<section>
  <div class="mb-2 flex flex-wrap items-center gap-2">
    <h2 class="flex-1 text-xs font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]">From Typserif</h2>
    <select class="field field-sm w-auto" aria-label="Font library" bind:value={libraryId} onchange={load}>
      {#each libraries as entry (entry.id)}
        <option value={entry.id}>{entry.name}</option>
      {/each}
    </select>
  </div>
  <p class="mb-3 text-xs text-[var(--color-ink-muted)]">Fonts in your account and teams are used by the web editor. Download them to use them on this device too.</p>

  {#if library === null}
    <p class="py-6 text-center text-sm text-[var(--color-ink-muted)]"><Icon icon="mdi:loading" class="inline animate-spin" /> Loading...</p>
  {:else if library.families.length === 0}
    <p class="rounded-md border border-dashed border-[var(--color-line)] px-4 py-6 text-center text-sm text-[var(--color-ink-muted)]">This library has no fonts yet.</p>
  {:else}
    <div class="grid grid-cols-1 gap-2 lg:grid-cols-2">
      {#each library.families as family (family.id)}
        <div class="card flex items-start gap-3 px-4 py-3">
          <div class="min-w-0 flex-1">
            <p class="truncate text-base font-medium">{family.family}</p>
            <p class="truncate text-xs text-[var(--color-ink-muted)]">
              {family.files.map((file) => styleLabel(file.weight, file.style !== "normal")).join(", ")}{family.source === "google" ? " · Google Fonts" : ""}
            </p>
          </div>
          <button class="btn btn-secondary" disabled={busy !== null} onclick={() => download(family)}>
            <Icon icon={busy === family.id ? "mdi:loading" : "mdi:download"} class={busy === family.id ? "animate-spin" : ""} /> Download
          </button>
          {#if library.can_edit}
            <button class="icon-btn hover:text-[var(--color-danger)]" disabled={busy !== null} title="Remove {family.family} from the cloud" aria-label="Remove {family.family} from the cloud" onclick={() => remove(family)}>
              <Icon icon="mdi:trash-can-outline" />
            </button>
          {/if}
        </div>
      {/each}
    </div>
  {/if}

  {#if googleEnabled && library?.can_edit}
    <div class="mt-6">
      <GoogleFontSearch actionLabel="Add to library" search={searchGoogleFonts} add={addGoogle} />
    </div>
  {/if}
</section>
