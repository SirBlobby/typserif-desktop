<script lang="ts">
  import Icon from "@iconify/svelte";
  import Modal from "#lib/components/Modal.svelte";
  import { tagColors, type Tag, type TagLibrary, type TagTarget } from "#lib/ts/tag-library";

  let { target, library, onclose }: { target: TagTarget; library: TagLibrary; onclose: () => void } = $props();

  const tagsStore = $derived(library.tags);
  const itemTagsStore = $derived(library.assignments);

  let newName = $state('');
  let errorMessage = $state('');
  let busy = $state(false);

  let selected = $derived($itemTagsStore.get(library.key(target)) ?? new Set<string>());

  async function run(task: () => Promise<unknown>) {
    busy = true;
    errorMessage = '';
    try {
      await task();
    } catch (error) {
      errorMessage = (error as Error).message;
    }
    busy = false;
  }

  function nextColor(color: string) {
    return tagColors[(tagColors.indexOf(color) + 1) % tagColors.length];
  }

  function addTag(event: SubmitEvent) {
    event.preventDefault();
    const name = newName.trim();
    if (!name) return;
    run(async () => {
      const tag = await library.create(name, tagColors[$tagsStore.length % tagColors.length]);
      await library.setItemTag(tag.id, target, true);
      newName = '';
    });
  }

  function toggle(tag: Tag) {
    run(() => library.setItemTag(tag.id, target, !selected.has(tag.id)));
  }
</script>

<Modal title="Tags" icon="mdi:tag-multiple-outline" {onclose}>
  <div class="flex flex-col gap-3">
    <p class="text-xs text-[var(--color-ink-muted)]">Tags for '{target.name}'. {library.note}</p>
    <form onsubmit={addTag} class="flex gap-2">
      <input
        bind:value={newName}
        maxlength="40"
        placeholder="New tag"
        aria-label="New tag name"
        class="field field-sm flex-1"
      />
      <button type="submit" disabled={busy || !newName.trim()} class="btn btn-primary">Add</button>
    </form>

    {#if $tagsStore.length === 0}
      <p class="text-sm text-[var(--color-ink-muted)]">You have no tags yet. Type a name above to make one.</p>
    {:else}
      <ul class="max-h-72 overflow-y-auto">
        {#each $tagsStore as tag (tag.id)}
          <li class="flex items-center gap-2 rounded-md px-1 py-1 hover:bg-[var(--color-surface-sunken)]">
            <input type="checkbox" checked={selected.has(tag.id)} disabled={busy} onchange={() => toggle(tag)} aria-label={`Tag with ${tag.name}`} class="rounded border-[var(--color-line)]" />
            <button
              type="button"
              onclick={() => run(() => library.update(tag.id, { color: nextColor(tag.color) }))}
              class="h-4 w-4 flex-shrink-0 rounded-full border border-black/10"
              style="background: {tag.color};"
              title="Change color"
              aria-label={`Change the color of ${tag.name}`}
            ></button>
            <span class="flex-1 truncate text-sm text-[var(--color-ink)]">{tag.name}</span>
            <button type="button" onclick={() => run(() => library.remove(tag.id))} class="rounded p-1 text-[var(--color-ink-muted)] hover:text-[var(--color-danger)]" title="Delete this tag everywhere" aria-label={`Delete ${tag.name}`}>
              <Icon icon="mdi:trash-can-outline" class="text-base" />
            </button>
          </li>
        {/each}
      </ul>
    {/if}

    {#if errorMessage}
      <p class="text-xs text-[var(--color-danger)]">{errorMessage}</p>
    {/if}
  </div>
</Modal>
