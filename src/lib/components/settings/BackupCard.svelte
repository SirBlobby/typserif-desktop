<script lang="ts">
  import Icon from "@iconify/svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import ToggleSwitch from "./ToggleSwitch.svelte";
  import { backUpTo, type BackupReport } from "#lib/ts/backup";
  import { app, setError } from "#lib/ts/state.svelte";

  let includeCloud = $state(true);
  let busy = $state(false);
  let report = $state<BackupReport | null>(null);

  async function backUp() {
    busy = true;
    try {
      report = (await backUpTo(includeCloud && app.account !== null)) ?? report;
    } catch (error) {
      setError(error);
    }
    busy = false;
  }
</script>

<SettingsCard title="Backup">
  <SettingsRow label="Back up everything to a ZIP" description="The workspace folder, the fonts and the reference library on this device. Settings and sign-in keys are left out.">
    <button class="btn btn-secondary" disabled={busy} onclick={backUp}>
      <Icon icon={busy ? "ph:circle-notch" : "ph:archive"} class={busy ? "animate-spin" : ""} />
      {busy ? "Backing up..." : "Back up..."}
    </button>
  </SettingsRow>
  {#if app.account}
    <SettingsRow label="Include Typserif" description="Also download every document, project and drawing in your account and your teams into the ZIP. This can take a while.">
      <ToggleSwitch label="Include Typserif" checked={includeCloud} disabled={busy} onchange={(value) => (includeCloud = value)} />
    </SettingsRow>
  {/if}
  {#if report}
    <div class="px-4 pb-3 text-[11px] text-[var(--color-ink-muted)]">
      <p>Saved {report.files} files{report.cloud_items > 0 ? `, ${report.cloud_items} from Typserif` : ""}.</p>
      {#each report.problems.slice(0, 5) as problem (problem)}
        <p class="text-[var(--color-danger)]">{problem}</p>
      {/each}
    </div>
  {/if}
</SettingsCard>
