<script lang="ts">
  import Icon from "@iconify/svelte";
  import { writeText } from "@tauri-apps/plugin-clipboard-manager";
  import { setError } from "#lib/ts/state.svelte";
  import { serverImportLine, type ServerPackage } from "#lib/ts/server-packages";

  let { pack }: { pack: ServerPackage } = $props();

  let copied = $state(false);

  async function copyImport() {
    try {
      await writeText(serverImportLine(pack));
      copied = true;
      setTimeout(() => (copied = false), 1500);
    } catch (error) {
      setError(error);
    }
  }
</script>

<article class="card flex flex-col gap-2 p-4">
  <div class="flex items-center gap-2">
    <Icon icon="ph:package" class="shrink-0 text-base text-[var(--color-accent)]" />
    <h3 class="min-w-0 flex-1 truncate text-sm font-semibold">{pack.name}</h3>
    <span class="text-[11px] text-[var(--color-ink-muted)]">{pack.latest_version} · {pack.visibility}</span>
  </div>
  <p class="line-clamp-2 text-xs text-[var(--color-ink-muted)]">{pack.description || `By ${pack.owner_name ?? pack.namespace}`}</p>
  <div class="mt-auto flex items-center gap-2">
    <code class="min-w-0 flex-1 truncate text-[11px]">@{pack.namespace}/{pack.name}:{pack.latest_version}</code>
    <button class="btn btn-secondary" onclick={copyImport}>{copied ? "Copied" : "Copy import"}</button>
  </div>
</article>
