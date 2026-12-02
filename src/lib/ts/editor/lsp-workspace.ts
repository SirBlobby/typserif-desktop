import type { Text } from "@codemirror/state";
import type { EditorView } from "@codemirror/view";
import { LSPPlugin, Workspace, type LSPClient, type WorkspaceFile } from "@codemirror/lsp-client";

type OpenProjectFile = (path: string) => Promise<EditorView | null>;

class OpenFile implements WorkspaceFile {
  version = 0;

  constructor(
    readonly uri: string,
    readonly languageId: string,
    readonly view: EditorView,
    public doc: Text,
  ) {}

  getView() {
    return this.view;
  }
}

function decodeUri(uri: string): string {
  try {
    return decodeURIComponent(uri);
  } catch {
    return uri;
  }
}

function comparableUri(uri: string): string {
  return decodeUri(uri).replace(/^file:\/\/\/([A-Z]):/, (_, drive: string) => `file:///${drive.toLowerCase()}:`);
}

export function projectPath(rootUri: string, uri: string): string | null {
  const root = `${comparableUri(rootUri).replace(/\/+$/, "")}/`;
  const file = comparableUri(uri);
  return file.startsWith(root) ? file.slice(root.length) : null;
}

export function filePathFromUri(uri: string): string {
  return decodeUri(uri).replace(/^file:\/\//, "").replace(/^\/([A-Za-z]:)/, "$1");
}

export class ProjectWorkspace extends Workspace {
  files: OpenFile[] = [];

  constructor(
    client: LSPClient,
    private rootUri: string,
    private openProjectFile: OpenProjectFile,
  ) {
    super(client);
  }

  syncFiles() {
    const updates = [];
    for (const file of this.files) {
      const plugin = LSPPlugin.get(file.view);
      if (!plugin || plugin.unsyncedChanges.empty) continue;
      updates.push({ changes: plugin.unsyncedChanges, file, prevDoc: file.doc });
      file.doc = file.view.state.doc;
      file.version += 1;
      plugin.clear();
    }
    return updates;
  }

  openFile(uri: string, languageId: string, view: EditorView) {
    const file = new OpenFile(uri, languageId, view, view.state.doc);
    this.files.push(file);
    this.client.didOpen(file);
  }

  closeFile(uri: string) {
    if (!this.getFile(uri)) return;
    this.files = this.files.filter((file) => file.uri !== uri);
    this.client.didClose(uri);
  }

  async displayFile(uri: string) {
    const path = projectPath(this.rootUri, uri);
    return path === null ? null : this.openProjectFile(path);
  }
}
