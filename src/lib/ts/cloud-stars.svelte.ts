import * as api from "./api";
import { app, setError } from "./state.svelte";

export type StarKind = "document" | "project";

export interface CloudStar {
  kind: StarKind;
  id: string;
  name: string;
}

class CloudStarList {
  items = $state<CloudStar[]>([]);

  async refresh() {
    if (!app.account) {
      this.items = [];
      return;
    }
    const stars = await api.cloudStars().catch(() => null);
    if (!stars) return;
    this.items = [
      ...stars.projects.map((project): CloudStar => ({ kind: "project", id: project.id, name: project.name })),
      ...stars.documents.map((document): CloudStar => ({ kind: "document", id: document.id, name: document.title })),
    ];
  }

  has(kind: StarKind, id: string) {
    return this.items.some((item) => item.kind === kind && item.id === id);
  }

  async toggle(kind: StarKind, id: string) {
    try {
      await api.cloudSetStar(kind, id, !this.has(kind, id));
      await this.refresh();
    } catch (error) {
      setError(error);
    }
  }
}

export const cloudStars = new CloudStarList();
