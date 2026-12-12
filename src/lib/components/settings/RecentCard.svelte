<script lang="ts">
  import Icon from "@iconify/svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import { library } from "#lib/ts/library.svelte";
  import { clearCloudRecent } from "#lib/ts/recent";
  import { app, refreshCloud } from "#lib/ts/state.svelte";

  let busy = $state(false);
  let message = $state("");

  async function clearRecent() {
    busy = true;
    message = "";
    library.clearRecent();
    if (app.account) {
      try {
        await clearCloudRecent();
        await refreshCloud();
        message = "Cleared the recent items here and in Typserif.";
      } catch {
        message = "Cleared the recent items on this device. Your Typserif server could not clear its list; update it to do this from the app.";
      }
    } else {
      message = "Cleared the recent items.";
    }
    busy = false;
  }
</script>

<SettingsCard title="Recent items">
  <SettingsRow
    label="Clear recent items"
    description={app.account
      ? "Empties the Recent list in the sidebar and Continue where you left off in the cloud view, which is shared with the web."
      : "Empties the Recent list in the sidebar."}
  >
    <button class="btn btn-secondary" disabled={busy} onclick={clearRecent}>
      <Icon icon={busy ? "ph:circle-notch" : "ph:clock-counter-clockwise"} class={busy ? "animate-spin" : ""} />
      Clear
    </button>
  </SettingsRow>
  {#if message}
    <p class="px-4 pb-3 text-[11px] text-[var(--color-ink-muted)]" role="status">{message}</p>
  {/if}
</SettingsCard>
