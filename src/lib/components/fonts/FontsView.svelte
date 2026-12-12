<script lang="ts">
  import Icon from "@iconify/svelte";
  import { onMount } from "svelte";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import ConfirmModal from "../ConfirmModal.svelte";
  import CloudFonts from "./CloudFonts.svelte";
  import GoogleFontSearch from "./GoogleFontSearch.svelte";
  import { pickFiles } from "#lib/ts/import";
  import { app, serverHas, setError, setStatus } from "#lib/ts/state.svelte";
  import { formatSize } from "#lib/ts/local-entries";
  import {
    addDeviceFonts,
    deviceFontsFolder,
    installGoogleFontOnDevice,
    searchGoogleFontsOnDevice,
    type GoogleFamily,
    listDeviceFonts,
    removeDeviceFonts,
    styleLabel,
    type DeviceFontFamily,
  } from "#lib/ts/fonts-library";

  let families = $state<DeviceFontFamily[]>([]);
  let loaded = $state(false);
  let pendingRemoval = $state<DeviceFontFamily | null>(null);

  async function load() {
    try {
      families = await listDeviceFonts();
    } catch (error) {
      setError(error);
    }
    loaded = true;
  }

  async function addFonts() {
    const sources = await pickFiles("fonts");
    if (sources.length === 0) return;
    try {
      const added = await addDeviceFonts(sources);
      setStatus(`Added ${added} font ${added === 1 ? "file" : "files"}`);
      await load();
    } catch (error) {
      setError(error);
    }
  }

  async function removeFamily(family: DeviceFontFamily) {
    pendingRemoval = null;
    try {
      await removeDeviceFonts([...new Set(family.styles.map((style) => style.file_name))]);
      await load();
    } catch (error) {
      setError(error);
    }
  }

  async function addGoogleFont(family: GoogleFamily) {
    const added = await installGoogleFontOnDevice(family.family);
    setStatus(`Added ${family.family} (${added} ${added === 1 ? "style" : "styles"}) to this device`);
    await load();
  }

  async function openFolder() {
    const folder = await deviceFontsFolder();
    if (folder) revealItemInDir(folder).catch(setError);
  }

  function familySize(family: DeviceFontFamily) {
    const files = new Map(family.styles.map((style) => [style.file_name, style.size_bytes]));
    return formatSize([...files.values()].reduce((total, size) => total + size, 0));
  }

  onMount(load);
</script>

<div class="scroll-thin h-full overflow-y-auto bg-[var(--color-surface-muted)] px-6 py-6 lg:px-10">
  <header class="mb-6 flex flex-wrap items-center gap-3">
    <div class="min-w-0 flex-1">
      <h1 class="text-2xl font-bold text-[var(--color-ink)]">Fonts</h1>
      <p class="text-xs text-[var(--color-ink-muted)]">Fonts added here work in every document and project on this device, next to the fonts installed on your computer.</p>
    </div>
    <button class="btn btn-secondary btn-lg bg-[var(--color-surface)]" onclick={openFolder}>
      <Icon icon="ph:folder-open" class="text-lg" /> Show folder
    </button>
    <button class="btn btn-primary btn-lg font-semibold" onclick={addFonts}>
      <Icon icon="mdi:plus" class="text-lg" /> Add fonts
    </button>
  </header>

  <section class="mb-8">
    <h2 class="mb-2 text-xs font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]">On this device</h2>
    {#if loaded && families.length === 0}
      <p class="rounded-md border border-dashed border-[var(--color-line)] px-4 py-6 text-center text-sm text-[var(--color-ink-muted)]">
        No fonts added yet. Add TTF, OTF, TTC or OTC files{app.account ? ", or download them from Typserif below" : ""}.
      </p>
    {/if}
    <div class="grid grid-cols-1 gap-2 lg:grid-cols-2">
      {#each families as family (family.family)}
        <div class="card px-4 py-3">
          <div class="flex items-start gap-3">
            <div class="min-w-0 flex-1">
              <p class="truncate text-lg" style="font-family: '{family.family}'">{family.family}</p>
              <p class="text-xs text-[var(--color-ink-muted)]">{family.styles.length} {family.styles.length === 1 ? "style" : "styles"} · {familySize(family)}</p>
            </div>
            <button class="icon-btn hover:text-[var(--color-danger)]" title="Remove {family.family}" aria-label="Remove {family.family}" onclick={() => (pendingRemoval = family)}>
              <Icon icon="mdi:trash-can-outline" />
            </button>
          </div>
          <div class="mt-2 flex flex-wrap gap-1.5">
            {#each family.styles as style (`${style.file_name}:${style.weight}:${style.italic}`)}
              <span class="chip bg-[var(--color-surface-sunken)] text-[var(--color-ink)]" title={style.file_name}>{styleLabel(style.weight, style.italic)}</span>
            {/each}
          </div>
        </div>
      {/each}
    </div>
  </section>

  <section class="mb-8">
    <h2 class="mb-2 text-xs font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]">Google Fonts</h2>
    <p class="mb-3 text-xs text-[var(--color-ink-muted)]">Download a family from Google Fonts onto this device. Every style of the family is added.</p>
    <GoogleFontSearch actionLabel="Add to this device" search={searchGoogleFontsOnDevice} add={addGoogleFont} />
  </section>

  {#if serverHas("fonts")}
    <CloudFonts ondownloaded={load} />
  {:else if app.account}
    <p class="rounded-md border border-dashed border-[var(--color-line)] px-4 py-6 text-center text-sm text-[var(--color-ink-muted)]">
      Your Typserif server is too old to share its fonts with this app. Update it to download your account's and teams' fonts here.
    </p>
  {/if}
</div>

{#if pendingRemoval}
  {@const family = pendingRemoval}
  <ConfirmModal
    title="Remove {family.family}?"
    message="Documents that use this font fall back to another font on this device."
    confirmLabel="Remove"
    onconfirm={() => removeFamily(family)}
    onclose={() => (pendingRemoval = null)}
  />
{/if}
