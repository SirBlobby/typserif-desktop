<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "@iconify/svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import * as api from "#lib/ts/api";
  import { openCloudSpace } from "#lib/ts/cloud-spaces";
  import { library } from "#lib/ts/library.svelte";
  import { app, browseTo } from "#lib/ts/state.svelte";
  import { teamColor, teamIcon } from "#lib/ts/team-icons";
  import AccountMenu from "./sidebar/AccountMenu.svelte";
  import SidebarItem from "./sidebar/SidebarItem.svelte";
  import SidebarLibrary from "./sidebar/SidebarLibrary.svelte";
  import SidebarShortcuts from "./SidebarShortcuts.svelte";

  interface Props {
    onsettings: () => void;
    onsignin: () => void;
  }

  let { onsettings, onsignin }: Props = $props();

  const COLLAPSED_KEY = "typst-desktop-browser-sidebar-collapsed";
  const UNIVERSE_URL = "https://typst.app/universe/";

  function readCollapsed() {
    try {
      return localStorage.getItem(COLLAPSED_KEY) === "true";
    } catch {
      return false;
    }
  }

  let collapsed = $state(readCollapsed());
  let version = $state("");

  const inWorkspace = $derived(app.scope === "local" && !app.currentDir.startsWith("shortcut:"));
  const inPersonalCloud = $derived(app.scope === "cloud" && app.cloudSpace === null);

  onMount(async () => {
    version = await api.appInfo().then((info) => info.version).catch(() => "");
  });

  function toggleCollapsed() {
    collapsed = !collapsed;
    try {
      localStorage.setItem(COLLAPSED_KEY, String(collapsed));
    } catch {}
  }

  function openWorkspace() {
    app.scope = "local";
    browseTo("");
  }
</script>

{#snippet groupLabel(label: string)}
  {#if collapsed}
    <div class="mx-2 mb-2 h-px bg-[var(--color-line)]"></div>
  {:else}
    <p class="px-2.5 pb-1.5 text-[11px] font-semibold uppercase tracking-wider text-[var(--color-ink-subtle)]">{label}</p>
  {/if}
{/snippet}

<aside
  class="flex shrink-0 flex-col border-r border-[var(--color-line)] bg-[var(--color-surface)] transition-[width] duration-200
    {collapsed ? 'w-14' : 'w-60'}"
>
  <div class={collapsed ? "p-2" : "px-3 pb-2 pt-3"}>
    <button class="btn btn-primary h-9 w-full text-[13px] {collapsed ? 'px-0' : ''}" title="New document or project" aria-label="New" onclick={() => (app.scope = "templates")}>
      <Icon icon="ph:plus" class="text-base" />
      {#if !collapsed}New{/if}
    </button>
  </div>

  <nav class="scroll-thin flex-1 space-y-5 overflow-y-auto overflow-x-hidden {collapsed ? 'p-2' : 'px-3 py-2'}">
    <div class="space-y-0.5">
      {@render groupLabel("This computer")}
      <SidebarItem label="Workspace" icon="ph:house" {collapsed} active={inWorkspace} onclick={openWorkspace} />
      <SidebarShortcuts {collapsed} />
    </div>

    {#if library.starred.length > 0}
      <div class="space-y-0.5">
        {@render groupLabel("Starred")}
        <SidebarLibrary items={library.starred} {collapsed} />
      </div>
    {/if}

    {#if library.recent.length > 0 && !collapsed}
      <div class="space-y-0.5">
        {@render groupLabel("Recent")}
        <SidebarLibrary items={library.recent} {collapsed} />
      </div>
    {/if}

    {#if app.account}
      <div class="space-y-0.5">
        {@render groupLabel("Cloud")}
        <SidebarItem label="Home" icon="ph:cloud" {collapsed} active={inPersonalCloud && app.cloudFolder !== "shared"} onclick={() => openCloudSpace(null)} />
        <SidebarItem label="Shared" icon="ph:users-three" {collapsed} active={inPersonalCloud && app.cloudFolder === "shared"} onclick={() => openCloudSpace(null, "shared")} />
      </div>
      {#if app.cloudSpaces.length > 0}
        <div class="space-y-0.5">
          {@render groupLabel("Teams")}
          {#each app.cloudSpaces as space (space.id)}
            <SidebarItem
              label={space.name}
              icon={teamIcon(space)}
              color={teamColor(space)}
              {collapsed}
              title={space.description || space.name}
              active={app.scope === "cloud" && app.cloudSpace === space.id}
              onclick={() => openCloudSpace(space.id)}
            />
          {/each}
        </div>
      {/if}
    {/if}

    <div class="space-y-0.5">
      {@render groupLabel("Library")}
      <SidebarItem label="Packages" icon="ph:package" {collapsed} active={app.scope === "packages"} onclick={() => (app.scope = "packages")} />
      <SidebarItem label="Typst Universe" icon="ph:planet" {collapsed} trailingIcon="ph:arrow-square-out" onclick={() => openUrl(UNIVERSE_URL)} />
    </div>
  </nav>

  <div class="border-t border-[var(--color-line)] {collapsed ? 'space-y-1 p-2' : 'px-3 py-2'}">
    <AccountMenu {collapsed} {onsettings} {onsignin} />
    <div class="mt-1 flex items-center gap-1 {collapsed ? 'flex-col' : 'pl-2.5'}">
      {#if !collapsed}
        <span class="flex-1 text-[11px] text-[var(--color-ink-subtle)]">{version ? `v${version}` : ""}</span>
      {/if}
      <button class="icon-btn" title="Settings" aria-label="Settings" onclick={onsettings}>
        <Icon icon="ph:gear-six" class="text-base" />
      </button>
      <button class="icon-btn" title={collapsed ? "Expand sidebar" : "Collapse sidebar"} aria-label={collapsed ? "Expand sidebar" : "Collapse sidebar"} aria-expanded={!collapsed} onclick={toggleCollapsed}>
        <Icon icon="ph:sidebar-simple" class="text-base" />
      </button>
    </div>
  </div>
</aside>
