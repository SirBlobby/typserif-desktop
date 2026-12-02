<script lang="ts">
  import SidebarItem from "./SidebarItem.svelte";
  import { cloudStars, type CloudStar } from "#lib/ts/cloud-stars.svelte";
  import * as api from "#lib/ts/api";
  import { app, downloadDocument, linkedDocument, linkedProject, openTarget } from "#lib/ts/state.svelte";

  interface Props {
    collapsed: boolean;
    oncloneproject: (projectId: string, name: string) => void;
  }

  let { collapsed, oncloneproject }: Props = $props();

  async function loadLinks() {
    app.linkedDocuments = await api.cloudLinkedDocuments().catch(() => app.linkedDocuments);
    app.linkedProjects = await api.cloudLinkedProjects().catch(() => app.linkedProjects);
  }

  async function openStar(star: CloudStar) {
    await loadLinks();
    const linked = star.kind === "project" ? linkedProject(star.id) : linkedDocument(star.id);
    if (linked) {
      await openTarget(linked.path);
    } else if (star.kind === "project") {
      oncloneproject(star.id, star.name);
    } else {
      const path = await downloadDocument(star.id, star.name);
      if (path) await openTarget(path);
    }
  }
</script>

{#each cloudStars.items as star (`${star.kind}:${star.id}`)}
  <SidebarItem
    label={star.name}
    icon={star.kind === "project" ? "ph:folder-star" : "ph:file-text"}
    trailingIcon="ph:cloud"
    title={`${star.name} (cloud)`}
    {collapsed}
    onclick={() => openStar(star)}
  />
{/each}
