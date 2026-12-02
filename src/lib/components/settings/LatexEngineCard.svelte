<script lang="ts">
  import { onMount } from "svelte";
  import SettingsCard from "./SettingsCard.svelte";
  import SettingsRow from "./SettingsRow.svelte";
  import { installLatexEngine, latexEngineStatus, removeLatexEngine, type LatexEngineStatus } from "#lib/ts/latex-engine";
  import { app, compile } from "#lib/ts/state.svelte";

  let status = $state<LatexEngineStatus | null>(null);
  let working = $state(false);
  let problem = $state("");

  async function change(action: () => Promise<void>) {
    working = true;
    problem = "";
    try {
      await action();
      if (app.target) compile();
    } catch (error) {
      problem = String(error);
    } finally {
      status = await latexEngineStatus().catch(() => status);
      working = false;
    }
  }

  onMount(async () => {
    status = await latexEngineStatus().catch(() => null);
  });
</script>

{#if status}
  <SettingsCard title="LaTeX">
    <SettingsRow
      label="Full LaTeX with Tectonic"
      description={status.supported
        ? `Adds packages, \\input and bibliographies. Downloads Tectonic ${status.version}, and LaTeX packages the first time a document needs them. LaTeX files can read other files on this computer, so only open ones you trust.`
        : "Tectonic is not available for this computer."}
    >
      {#if status.installed}
        <button class="btn btn-secondary h-8" disabled={working} onclick={() => change(removeLatexEngine)}>{working ? "Working..." : "Remove"}</button>
      {:else if status.supported}
        <button class="btn btn-primary h-8" disabled={working} onclick={() => change(installLatexEngine)}>{working ? "Downloading..." : "Download"}</button>
      {/if}
    </SettingsRow>
  </SettingsCard>
  {#if problem}
    <p class="text-xs text-[var(--color-danger)]" role="alert">{problem}</p>
  {/if}
{/if}
