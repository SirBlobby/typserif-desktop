<script lang="ts">
  import { platformKeys } from "#lib/ts/platform";
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { getSettings } from "#lib/ts/api";
  import { loadAppearance } from "#lib/ts/state.svelte";

  let title = $state("");
  let text = $state("");
  let signedIn = $state(false);
  let addToCloud = $state(true);
  let saving = $state(false);
  let errorMessage = $state("");
  let textArea = $state<HTMLTextAreaElement | null>(null);

  onMount(async () => {
    loadAppearance();
    textArea?.focus();
    const settings = await getSettings().catch(() => null);
    signedIn = !!settings?.device_token;
  });

  async function save() {
    if (!text.trim() || saving) return;
    saving = true;
    errorMessage = "";
    try {
      const path = await invoke<string>("save_quick_note", { title, text });
      if (signedIn && addToCloud) {
        const name = path.split("/").pop()?.replace(/\.typ$/, "") ?? title;
        await invoke("cloud_create_document", { path, title: name }).catch((error) => {
          errorMessage = `Saved on this computer, but not in the cloud: ${error}`;
        });
      }
      if (!errorMessage) await getCurrentWindow().close();
    } catch (error) {
      errorMessage = String(error);
    }
    saving = false;
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      save();
    } else if (event.key === "Escape") {
      getCurrentWindow().close();
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<main class="flex h-screen flex-col gap-2 bg-[var(--color-surface)] p-3 text-[var(--color-ink)]">
  <input bind:value={title} placeholder="Title (optional)" aria-label="Title" class="field field-sm" />
  <textarea bind:this={textArea} bind:value={text} placeholder="Write your note. Typst markup works." aria-label="Note" class="field min-h-0 flex-1 resize-none font-mono text-sm"></textarea>
  {#if errorMessage}
    <p class="text-xs text-[var(--color-danger)]">{errorMessage}</p>
  {/if}
  <div class="flex items-center gap-3 text-xs text-[var(--color-ink-muted)]">
    {#if signedIn}
      <label class="flex items-center gap-1.5"><input type="checkbox" bind:checked={addToCloud} /> Also add to my cloud drive</label>
    {/if}
    <span class="flex-1">Saved in Quick notes in your workspace. {platformKeys("Ctrl+Enter")} saves, Esc closes.</span>
    <button class="btn btn-primary" onclick={save} disabled={!text.trim() || saving}>{saving ? "Saving..." : "Save note"}</button>
  </div>
</main>
