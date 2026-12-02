import * as api from "./api";
import type { CloudDocument, CloudFile, CloudFolder, ProjectSummary } from "./api";

export interface CloudDriveIndex {
  folders: CloudFolder[];
  projects: ProjectSummary[];
  documents: CloudDocument[];
  files: CloudFile[];
}

const PARALLEL_FOLDERS = 6;

class CloudSearch {
  index = $state.raw<CloudDriveIndex | null>(null);
  loading = $state(false);
  incomplete = $state(false);
  private lastRequest = 0;

  clear() {
    this.lastRequest += 1;
    this.index = null;
    this.loading = false;
    this.incomplete = false;
  }

  async load() {
    const request = ++this.lastRequest;
    this.loading = true;
    let failed = false;
    const orEmpty = <T>(pending: Promise<T[]>) =>
      pending.catch((): T[] => {
        failed = true;
        return [];
      });

    const [folders, projects] = await Promise.all([orEmpty(api.cloudListFolders()), orEmpty(api.cloudListProjects())]);
    const waiting: (string | null)[] = [null, ...folders.map((folder) => folder.id)];
    const documents: CloudDocument[] = [];
    const files: CloudFile[] = [];

    const readFolders = async () => {
      while (waiting.length > 0 && request === this.lastRequest) {
        const folderId = waiting.shift() ?? null;
        const [folderDocuments, folderFiles] = await Promise.all([
          orEmpty(api.cloudListDocuments(folderId)),
          orEmpty(api.cloudListFiles(folderId)),
        ]);
        documents.push(...folderDocuments);
        files.push(...folderFiles);
      }
    };
    await Promise.all(Array.from({ length: PARALLEL_FOLDERS }, readFolders));

    if (request !== this.lastRequest) return;
    this.index = { folders, projects, documents, files };
    this.incomplete = failed;
    this.loading = false;
  }
}

export const cloudSearch = new CloudSearch();
