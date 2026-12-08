<script lang="ts">
  import { tick, untrack } from "svelte";
  import Icon from "@iconify/svelte";
  import PersonAvatar from "./PersonAvatar.svelte";
  import { mentionablePeopleStore, mentionQuery, toEditableText, toStoredText } from "#lib/ts/review/mentions";
  import type { PersonSummary } from "#lib/ts/review/people";

  let { placeholder, submitLabel, initialValue = "", onSubmit, onCancel }: {
    placeholder: string;
    submitLabel: string;
    initialValue?: string;
    onSubmit: (content: string) => Promise<void>;
    onCancel?: () => void;
  } = $props();

  const MAX_SUGGESTIONS = 6;
  const editable = untrack(() => toEditableText(initialValue));

  let content = $state(editable.text);
  let chosen = editable.chosen;
  let sending = $state(false);
  let errorMessage = $state("");
  let textarea = $state<HTMLTextAreaElement | null>(null);
  let mention = $state<{ start: number; query: string } | null>(null);
  let highlighted = $state(0);

  let suggestions = $derived(
    mention ? $mentionablePeopleStore.filter((person) => person.name.toLowerCase().includes(mention!.query)).slice(0, MAX_SUGGESTIONS) : [],
  );

  function updateMention() {
    mention = textarea ? mentionQuery(content, textarea.selectionStart) : null;
    highlighted = 0;
  }

  async function choose(person: PersonSummary) {
    if (!mention || !textarea) return;
    const caret = textarea.selectionStart;
    const insertion = `@${person.name} `;
    content = content.slice(0, mention.start) + insertion + content.slice(caret);
    chosen.set(person.name, person.id);
    const position = mention.start + insertion.length;
    mention = null;
    await tick();
    textarea.focus();
    textarea.setSelectionRange(position, position);
  }

  async function submit() {
    if (!content.trim() || sending) return;
    sending = true;
    errorMessage = "";
    try {
      await onSubmit(toStoredText(content.trim(), chosen));
      content = "";
      chosen = new Map();
    } catch (err) {
      errorMessage = (err as Error).message;
    }
    sending = false;
  }

  function handleKeydown(event: KeyboardEvent) {
    if (suggestions.length > 0) {
      if (event.key === "ArrowDown" || event.key === "ArrowUp") {
        event.preventDefault();
        highlighted = (highlighted + (event.key === "ArrowDown" ? 1 : -1) + suggestions.length) % suggestions.length;
        return;
      }
      if (event.key === "Enter" || event.key === "Tab") {
        event.preventDefault();
        choose(suggestions[highlighted]);
        return;
      }
      if (event.key === "Escape") {
        event.preventDefault();
        event.stopPropagation();
        mention = null;
        return;
      }
    }
    if (event.key === "Enter" && !event.shiftKey) {
      event.preventDefault();
      submit();
    } else if (event.key === "Escape" && onCancel) {
      onCancel();
    }
  }
</script>

<div class="relative flex flex-col gap-2">
  {#if suggestions.length > 0}
    <ul class="menu absolute bottom-full left-0 z-20 mb-1 w-60" role="listbox" aria-label="People to mention">
      {#each suggestions as person, index (person.id)}
        <li>
          <button type="button" role="option" aria-selected={index === highlighted} class="menu-item {index === highlighted ? 'bg-[var(--color-surface-sunken)]' : ''}" onmousedown={(event) => { event.preventDefault(); choose(person); }}>
            <PersonAvatar {person} sizeClass="h-5 w-5" textClass="text-[9px]" />
            <span class="truncate">{person.name}</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
  <textarea
    bind:this={textarea}
    bind:value={content}
    {placeholder}
    rows="2"
    oninput={updateMention}
    onclick={updateMention}
    onkeydown={handleKeydown}
    class="field resize-none text-[13px]"
  ></textarea>
  {#if errorMessage}
    <p class="text-xs text-[var(--color-danger)]">{errorMessage}</p>
  {/if}
  <div class="flex items-center justify-end gap-2">
    {#if onCancel}
      <button type="button" onclick={onCancel} class="rounded-md px-2.5 py-1 text-xs font-medium text-[var(--color-ink-muted)] hover:bg-[var(--color-surface-sunken)]">Cancel</button>
    {/if}
    <button type="button" onclick={submit} disabled={!content.trim() || sending} class="btn btn-primary">
      <Icon icon={sending ? 'ph:circle-notch' : 'ph:paper-plane-right'} class="text-sm {sending ? 'animate-spin' : ''}" />
      {submitLabel}
    </button>
  </div>
</div>
