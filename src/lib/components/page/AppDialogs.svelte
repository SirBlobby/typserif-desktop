<script lang="ts">
  import ConflictModal from "#lib/components/ConflictModal.svelte";
  import LoginModal from "#lib/components/LoginModal.svelte";
  import SettingsModal from "#lib/components/SettingsModal.svelte";
  import { close, dialogs } from "#lib/ts/page/dialogs.svelte";
  import {
    app,
    cancelCollabConflict,
    refreshAccount,
    resolveCollabConflict,
    setStatus,
  } from "#lib/ts/state.svelte";
  import { resolveConflicts, resolveDocumentConflicts } from "#lib/ts/page/cloud-actions";

  const dialog = $derived(dialogs.current);
</script>

{#if dialog.kind === "login"}
  <LoginModal
    serverUrl={app.settings?.server_url ?? ""}
    onsuccess={async () => {
      close();
      await refreshAccount();
      app.scope = "cloud";
      setStatus("Connected to Typserif");
    }}
    onclose={close}
  />
{:else if dialog.kind === "settings"}
  <SettingsModal initialSection={dialog.section} onclose={close} onsignin={() => (dialogs.current = { kind: "login" })} />
{:else if dialog.kind === "conflicts"}
  <ConflictModal
    conflicts={app.conflicts}
    onresolve={app.documentLink ? resolveDocumentConflicts : resolveConflicts}
    onclose={close}
  />
{/if}

{#if app.collabConflict}
  <ConflictModal
    conflicts={[app.collabConflict]}
    onresolve={(resolutions) => resolveCollabConflict(resolutions[0]?.content ?? "")}
    onclose={cancelCollabConflict}
  />
{/if}
