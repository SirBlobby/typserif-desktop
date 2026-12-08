<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { EditorView, keymap, highlightActiveLine, drawSelection } from "@codemirror/view";
  import { EditorSelection, EditorState, Compartment, type Extension } from "@codemirror/state";
  import { searchKeymap } from "@codemirror/search";
  import { defaultKeymap, history, indentWithTab } from "@codemirror/commands";
  import {
    bracketMatching,
    indentOnInput,
  } from "@codemirror/language";
  import { autocompletion } from "@codemirror/autocomplete";
  import { lintGutter, setDiagnostics } from "@codemirror/lint";
  import { LSPClient, languageServerExtensions } from "@codemirror/lsp-client";
  import { yCollab } from "y-codemirror.next";
  import type { Awareness } from "y-protocols/awareness";
  import type * as Y from "yjs";
  import { typst_lezer } from "codemirror-lang-typst/lezer";

  import { languageServerCompletions, typstCompletions } from "#lib/ts/completions";
  import { editorTheme } from "#lib/ts/editor-theme";
  import { LspBridge } from "#lib/ts/lsp";
  import { filePathFromUri, ProjectWorkspace } from "#lib/ts/editor/lsp-workspace";
  import { documentationTooltips } from "#lib/ts/editor/lsp/hover-tooltips";
  import { sanitizeHtml } from "#lib/ts/editor/markdown-preview";
  import { tooltipsInWorkArea } from "#lib/ts/editor/tooltip-space";
  import { lineCommentKeymap } from "#lib/ts/editor/line-comments";
  import { searchExtensions } from "#lib/ts/editor/search";
  import { editorSettingsStore } from "#lib/ts/editor/settings";
  import { editorPreferenceExtensions } from "#lib/ts/editor/preferences";
  import { rememberPosition, rememberedPosition } from "#lib/ts/editor/view-positions";
  import { historyFields, rememberedHistory, rememberHistory } from "#lib/ts/editor/undo-history";
  import { loadEditorFont } from "#lib/ts/editor/fonts";
  import { app } from "#lib/ts/state.svelte";
  import { slashCommands } from "#lib/ts/editor/slash/slash-extension";
  import { keybindModeExtension } from "#lib/ts/editor/keybind-mode";
  import { imagePaste } from "#lib/ts/editor/image-paste";
  import { loadSnippets, snippetCompletions } from "#lib/ts/editor/snippets";
  import { editorFileKind, commentMarkerFor, dataFileLanguage } from "#lib/ts/editor/file-kind";
  import type { Diagnostic } from "#lib/ts/api";

  interface Props {
    content: string;
    filePath: string;
    targetPath: string;
    enableLsp?: boolean;
    diagnostics?: Diagnostic[];
    collab?: { text: Y.Text; awareness: Awareness } | null;
    extensions?: Extension[];
    slash?: boolean;
    onchange: (value: string) => void;
    onlspstatus?: (status: "off" | "starting" | "on" | "unavailable") => void;
    onready?: (view: EditorView | null) => void;
    onopenfile?: (path: string) => Promise<EditorView | null>;
  }

  let {
    content,
    filePath,
    targetPath,
    enableLsp = true,
    diagnostics = [],
    collab = null,
    extensions = [],
    slash = true,
    onchange,
    onlspstatus,
    onready,
    onopenfile,
  }: Props = $props();

  let host: HTMLDivElement;
  let view: EditorView | null = null;
  let positionKey = "";

  const languageSlot = new Compartment();
  const lspSlot = new Compartment();
  const themeSlot = new Compartment();
  const collabSlot = new Compartment();
  const preferencesSlot = new Compartment();
  const extraSlot = new Compartment();
  const slashSlot = new Compartment();
  const historySlot = new Compartment();
  const keybindModeSlot = new Compartment();
  let currentKeybindMode = "";
  let unsubscribePreferences: (() => void) | null = null;

  const bridge = new LspBridge();

  const fileKind = $derived(editorFileKind(filePath));
  const isLatex = $derived(fileKind === "latex");
  const isTypst = $derived(fileKind === "typst");

  async function loadLatexLanguage() {
    const { latex } = await import("codemirror-lang-latex");
    return latex({
      autoCloseTags: true,
      autoCloseBrackets: false,
      enableLinting: true,
      enableTooltips: true,
      enableAutocomplete: true,
      fileName: filePath,
    });
  }

  async function connectLsp() {
    if (!enableLsp || !isTypst || !view) return;

    onlspstatus?.("starting");
    try {
      const handle = await bridge.start(targetPath, () => {
        onlspstatus?.("off");
        view?.dispatch({ effects: lspSlot.reconfigure([]) });
      });
      if (!view) return;

      const client = new LSPClient({
        rootUri: handle.root_uri,
        timeout: 10000,
        extensions: [...languageServerExtensions(), documentationTooltips],
        sanitizeHTML: sanitizeHtml,
        workspace: (owner) => new ProjectWorkspace(owner, handle.root_uri, async (path) => (await onopenfile?.(path)) ?? null),
      }).connect(bridge.transport);

      const documentUri = `${handle.root_uri}/${filePath}`;
      view.dispatch({
        effects: lspSlot.reconfigure(client.plugin(documentUri, "typst")),
      });
      onlspstatus?.("on");
      pinEntrypoint(client, handle.document_uri);
    } catch {
      onlspstatus?.("unavailable");
    }
  }

  async function pinEntrypoint(client: LSPClient, entrypointUri: string) {
    try {
      await client.initializing;
      await client.request("workspace/executeCommand", {
        command: "tinymist.pinMain",
        arguments: [filePathFromUri(entrypointUri)],
      });
    } catch {}
  }

  onMount(() => {
    if (app.account) loadSnippets();
    positionKey = `${targetPath}/${filePath}`;
    const position = rememberedPosition(positionKey);
    const savedHistory = rememberedHistory(positionKey, content);
    const selection = EditorSelection.single(Math.min(position?.cursor ?? 0, content.length));
    const editorExtensions: Extension = [
      keybindModeSlot.of([]),
      preferencesSlot.of([]),
      lintGutter(),
      tooltipsInWorkArea,
      historySlot.of(history()),
      bracketMatching(),
      indentOnInput(),
      drawSelection(),
      highlightActiveLine(),
      languageSlot.of(isTypst ? typst_lezer().language : dataFileLanguage(fileKind)),
      lspSlot.of([]),
      themeSlot.of(editorTheme(app.theme === "dark", app.colorTheme)),
      collabSlot.of([]),
      extraSlot.of([]),
      slashSlot.of([]),
      imagePaste(fileKind),
      ...searchExtensions(),
      autocompletion({
        override: isTypst ? [snippetCompletions(fileKind), typstCompletions, languageServerCompletions] : [snippetCompletions(fileKind)],
      }),
      keymap.of([
        ...lineCommentKeymap(commentMarkerFor(fileKind)),
        ...searchKeymap,
        ...defaultKeymap,
        indentWithTab,
      ]),
      EditorView.updateListener.of((update) => {
        if (update.docChanged) onchange(update.state.doc.toString());
      }),
    ];
    const state = savedHistory
      ? EditorState.fromJSON({ doc: content, selection: selection.toJSON(), history: savedHistory }, { extensions: editorExtensions }, historyFields)
      : EditorState.create({ doc: content, selection, extensions: editorExtensions });
    view = new EditorView({ parent: host, scrollTo: position?.scroll, state });

    if (isLatex) {
      loadLatexLanguage()
        .then((languageExtension) => {
          view?.dispatch({ effects: languageSlot.reconfigure(languageExtension) });
        })
        .catch(() => {});
    }

    unsubscribePreferences = editorSettingsStore.subscribe((settings) => {
      view?.dispatch({ effects: preferencesSlot.reconfigure(editorPreferenceExtensions(settings, isTypst)) });
      if (settings.keybindMode !== currentKeybindMode) {
        currentKeybindMode = settings.keybindMode;
        keybindModeExtension(settings.keybindMode).then((extension) => {
          if (currentKeybindMode === settings.keybindMode) view?.dispatch({ effects: keybindModeSlot.reconfigure(extension) });
        });
      }
      loadEditorFont(settings.fontFamily).then(() => view?.requestMeasure());
    });

    onready?.(view);

    connectLsp();
  });

  onDestroy(() => {
    unsubscribePreferences?.();
    if (view) {
      rememberPosition(positionKey, view);
      rememberHistory(positionKey, view.state);
    }
    onready?.(null);
    bridge.stop();
    view?.destroy();
    view = null;
  });

  function laterDispatch(build: (current: EditorView) => void) {
    queueMicrotask(() => {
      if (!view) return;
      build(view);
    });
  }

  let boundCollab: { text: Y.Text; awareness: Awareness } | null = null;

  $effect(() => {
    const next = collab;
    if (next === boundCollab) return;

    laterDispatch((current) => {
      if (next) {
        const sharedText = next.text.toString();
        const unchanged = current.state.doc.toString() === sharedText;
        current.dispatch({
          changes: unchanged ? undefined : { from: 0, to: current.state.doc.length, insert: sharedText },
          effects: [historySlot.reconfigure([]), collabSlot.reconfigure(yCollab(next.text, next.awareness))],
        });
      } else {
        current.dispatch({ effects: [collabSlot.reconfigure([]), historySlot.reconfigure(history())] });
      }
      boundCollab = next;
    });
  });

  $effect(() => {
    const next = content;
    if (!view || collab) return;
    if (view.state.doc.toString() === next) return;

    laterDispatch((current) => {
      if (current.state.doc.toString() === next) return;
      current.dispatch({
        changes: { from: 0, to: current.state.doc.length, insert: next },
      });
    });
  });

  $effect(() => {
    const nextExtensions = extensions;
    laterDispatch((current) => {
      current.dispatch({ effects: extraSlot.reconfigure(nextExtensions) });
    });
  });

  $effect(() => {
    const palette = slash && $editorSettingsStore.slashCommands ? slashCommands({ fileKind, context: { commentMarker: commentMarkerFor(fileKind) } }) : [];
    laterDispatch((current) => {
      current.dispatch({ effects: slashSlot.reconfigure(palette) });
    });
  });

  $effect(() => {
    const isDark = app.theme === "dark";
    const colorTheme = app.colorTheme;
    laterDispatch((current) => {
      current.dispatch({ effects: themeSlot.reconfigure(editorTheme(isDark, colorTheme)) });
    });
  });

  $effect(() => {
    const entries = diagnostics;
    if (!view) return;

    laterDispatch((current) => {
      const doc = current.state.doc;
      const marks = entries
        .filter((entry) => entry.line !== null && entry.file === filePath)
        .map((entry) => {
          const line = doc.line(
            Math.min(Math.max(entry.line ?? 1, 1), doc.lines),
          );
          const from = Math.min(
            line.from + Math.max((entry.column ?? 1) - 1, 0),
            line.to,
          );
          return {
            from,
            to: line.to,
            severity: entry.severity.includes("warn")
              ? ("warning" as const)
              : ("error" as const),
            message: entry.message,
          };
        });

      current.dispatch(setDiagnostics(current.state, marks));
    });
  });
</script>

<div class="h-full overflow-hidden bg-[var(--color-surface)]" bind:this={host}></div>
