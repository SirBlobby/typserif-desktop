<script lang="ts">
  import { platformKeys } from "#lib/ts/platform";
  import SettingsHeader from "./SettingsHeader.svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import ToggleSwitch from "./ToggleSwitch.svelte";
  import { grammarAvailableStore } from "#lib/ts/editor/grammar/grammar-api";
  import { editorFonts, findEditorFont, loadEditorFont } from "#lib/ts/editor/fonts";
  import {
    defaultEditorSettings,
    editorSettingsStore,
    errorBarOptions,
    indentSizeOptions,
    keybindModeOptions,
    maxTabOptions,
    MAX_FONT_SIZE,
    MIN_FONT_SIZE,
    spellCheckLanguages,
    updateEditorSettings,
    type ErrorBarMode,
    type KeybindMode,
  } from "#lib/ts/editor/settings";
  import { minimapSizeOptions, type MinimapSize } from "#lib/ts/editor/minimap/minimap-sizes";

  let { fieldClass }: { fieldClass: string } = $props();

  const sampleText = "= Introduction\n#let total = 42\nThe quick brown fox jumps over the lazy dog.";

  let previewFont = $derived(findEditorFont($editorSettingsStore.fontFamily));

  $effect(() => {
    loadEditorFont($editorSettingsStore.fontFamily);
  });
</script>

<SettingsHeader title="Editor" description="Customize the code editor. Saved on this device." icon="ph:code" />

<div class="flex flex-col gap-4">
  <SettingsCard title="Text">
    <SettingsRow label="Font size" description="{MIN_FONT_SIZE} to {MAX_FONT_SIZE} pixels.">
      <input
        type="range"
        min={MIN_FONT_SIZE}
        max={MAX_FONT_SIZE}
        value={$editorSettingsStore.fontSize}
        oninput={(event) => updateEditorSettings({ fontSize: Number(event.currentTarget.value) })}
        class="w-32 accent-[var(--color-accent)]"
        aria-label="Font size"
      />
      <span class="w-10 text-right text-xs tabular-nums">{$editorSettingsStore.fontSize}px</span>
    </SettingsRow>
    <SettingsRow label="Font family" description="Web fonts download the first time you use them.">
      <select
        class={fieldClass}
        value={$editorSettingsStore.fontFamily}
        onchange={(event) => updateEditorSettings({ fontFamily: event.currentTarget.value })}
        aria-label="Font family"
      >
        {#each editorFonts as font (font.name)}
          <option value={font.name}>{font.name}</option>
        {/each}
      </select>
    </SettingsRow>
    <div class="px-4 py-3">
      <pre
        class="overflow-x-auto rounded-lg border border-[var(--color-line)] bg-[var(--color-editor)] p-3"
        style="font-family: {previewFont.stack}; font-size: {$editorSettingsStore.fontSize}px;">{sampleText}</pre>
    </div>
  </SettingsCard>

  <SettingsCard title="Spell checker">
    <SettingsRow label="Check spelling" description="Checks your writing and skips code, math, labels and links.">
      <ToggleSwitch label="Check spelling" checked={$editorSettingsStore.spellCheck} onchange={(checked) => updateEditorSettings({ spellCheck: checked })} />
    </SettingsRow>
    <SettingsRow label="Language" description="Uses the dictionaries available on this system.">
      <select
        class={fieldClass}
        value={$editorSettingsStore.spellCheckLanguage}
        disabled={!$editorSettingsStore.spellCheck}
        onchange={(event) => updateEditorSettings({ spellCheckLanguage: event.currentTarget.value })}
        aria-label="Spell check language"
      >
        {#each spellCheckLanguages as language (language.code)}
          <option value={language.code}>{language.label}</option>
        {/each}
      </select>
    </SettingsRow>
  </SettingsCard>

  <SettingsCard title="Editing">
    <SettingsRow label="Word wrap" description="Wrap long lines instead of scrolling sideways.">
      <ToggleSwitch label="Word wrap" checked={$editorSettingsStore.wordWrap} onchange={(checked) => updateEditorSettings({ wordWrap: checked })} />
    </SettingsRow>
    <SettingsRow label="Close brackets and quotes" description="Add the closing character when you type an opening one.">
      <ToggleSwitch label="Close brackets and quotes" checked={$editorSettingsStore.autoCloseBrackets} onchange={(checked) => updateEditorSettings({ autoCloseBrackets: checked })} />
    </SettingsRow>
    <SettingsRow label="Slash commands" description="Open the command list when you type / at the start of a line or after a space.">
      <ToggleSwitch label="Slash commands" checked={$editorSettingsStore.slashCommands} onchange={(checked) => updateEditorSettings({ slashCommands: checked })} />
    </SettingsRow>
    {#if $grammarAvailableStore}
      <SettingsRow label="Check grammar and style" description="Underlines grammar, punctuation and style mistakes, checked by your Typserif server. Hover over a mark for fixes.">
        <ToggleSwitch label="Check grammar and style" checked={$editorSettingsStore.grammarCheck} onchange={(checked) => updateEditorSettings({ grammarCheck: checked })} />
      </SettingsRow>
    {/if}
    <SettingsRow label="Format on save" description="Tidy Typst files with the language server each time you save.">
      <ToggleSwitch label="Format on save" checked={$editorSettingsStore.formatOnSave} onchange={(checked) => updateEditorSettings({ formatOnSave: checked })} />
    </SettingsRow>
    <SettingsRow label="Word goals and focus mode" description={platformKeys("Set a word goal per document, see your progress above the editor, and hide everything but the text with focus mode (Ctrl+Shift+Enter).")}>
      <ToggleSwitch label="Word goals and focus mode" checked={$editorSettingsStore.writingGoals} onchange={(checked) => updateEditorSettings({ writingGoals: checked })} />
    </SettingsRow>
    <SettingsRow label="Keys" description="Use Vim or Emacs keys in the editor. They take priority over the other shortcuts.">
      <select
        class={fieldClass}
        aria-label="Keys"
        value={$editorSettingsStore.keybindMode}
        onchange={(event) => updateEditorSettings({ keybindMode: event.currentTarget.value as KeybindMode })}
      >
        {#each keybindModeOptions as option (option.value)}
          <option value={option.value}>{option.label}</option>
        {/each}
      </select>
    </SettingsRow>
    <SettingsRow label="Indent size" description="Spaces added by the Tab key.">
      <select
        class={fieldClass}
        value={$editorSettingsStore.indentSize}
        onchange={(event) => updateEditorSettings({ indentSize: Number(event.currentTarget.value) })}
        aria-label="Indent size"
      >
        {#each indentSizeOptions as size (size)}
          <option value={size}>{size} spaces</option>
        {/each}
      </select>
    </SettingsRow>
  </SettingsCard>

  <SettingsCard title="Tabs">
    <SettingsRow label="Multiple tabs" description="Keep several project files open. When off, opening a file replaces the current one.">
      <ToggleSwitch label="Multiple tabs" checked={$editorSettingsStore.multipleTabs} onchange={(checked) => updateEditorSettings({ multipleTabs: checked })} />
    </SettingsRow>
    <SettingsRow label="Reopen tabs" description="Open the same tabs when you come back to a project.">
      <ToggleSwitch label="Reopen tabs" checked={$editorSettingsStore.restoreTabs} onchange={(checked) => updateEditorSettings({ restoreTabs: checked })} />
    </SettingsRow>
    <SettingsRow label="Tab limit" description="The oldest tab closes when you open more.">
      <select
        class={fieldClass}
        value={$editorSettingsStore.maxTabs}
        onchange={(event) => updateEditorSettings({ maxTabs: Number(event.currentTarget.value) })}
        aria-label="Tab limit"
      >
        {#each maxTabOptions as option (option.value)}
          <option value={option.value}>{option.label}</option>
        {/each}
      </select>
    </SettingsRow>
  </SettingsCard>

  <SettingsCard title="Preview">
    <SettingsRow label="Sync editor and preview" description="Clicking in the editor scrolls the preview to that spot, and clicking the preview jumps to its source.">
      <ToggleSwitch label="Sync editor and preview" checked={$editorSettingsStore.previewSync} onchange={(checked) => updateEditorSettings({ previewSync: checked })} />
    </SettingsRow>
    <SettingsRow label="Type in the preview" description="In Preview only, click a word on a page and type there. Typst files only.">
      <ToggleSwitch label="Type in the preview" checked={$editorSettingsStore.typeInPreview} onchange={(checked) => updateEditorSettings({ typeInPreview: checked })} />
    </SettingsRow>
    <SettingsRow label="Error bar" description="How errors show below the preview. Mistakes stay underlined in the code either way.">
      <select
        class={fieldClass}
        value={$editorSettingsStore.errorBar}
        onchange={(event) => updateEditorSettings({ errorBar: event.currentTarget.value as ErrorBarMode })}
        aria-label="Error bar"
      >
        {#each errorBarOptions as option (option.value)}
          <option value={option.value}>{option.label}</option>
        {/each}
      </select>
    </SettingsRow>
  </SettingsCard>

  <SettingsCard title="Layout">
    <SettingsRow label="Line numbers" description="Show line numbers next to the code.">
      <ToggleSwitch label="Line numbers" checked={$editorSettingsStore.lineNumbers} onchange={(checked) => updateEditorSettings({ lineNumbers: checked })} />
    </SettingsRow>
    <SettingsRow label="Minimap" description="Show an overview of the whole file on the right side.">
      <ToggleSwitch label="Minimap" checked={$editorSettingsStore.minimap} onchange={(checked) => updateEditorSettings({ minimap: checked })} />
    </SettingsRow>
    <SettingsRow label="Minimap size" description="Width of the minimap and how large its lines are drawn.">
      <select
        class={fieldClass}
        value={$editorSettingsStore.minimapSize}
        disabled={!$editorSettingsStore.minimap}
        onchange={(event) => updateEditorSettings({ minimapSize: event.currentTarget.value as MinimapSize })}
        aria-label="Minimap size"
      >
        {#each minimapSizeOptions as option (option.value)}
          <option value={option.value}>{option.label}</option>
        {/each}
      </select>
    </SettingsRow>
  </SettingsCard>

  <div class="flex justify-end">
    <button
      class="btn btn-secondary"
      onclick={() => editorSettingsStore.set(defaultEditorSettings)}
    >
      Reset to defaults
    </button>
  </div>
</div>
