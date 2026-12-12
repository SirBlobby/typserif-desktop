<script lang="ts">
  import { app } from "#lib/ts/state.svelte";

  let { sizeClass }: { sizeClass: string } = $props();

  const source = $derived(app.theme === "dark" ? "/logo-mark-light.svg" : "/logo-mark-dark.svg");
</script>

<img src={source} alt="Typserif Desktop" class="shrink-0 object-contain {sizeClass}" />
