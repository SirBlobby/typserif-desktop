<script lang="ts">
  import "../app.css";
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { bootstrap } from "#lib/ts/state.svelte";

  let { children } = $props();

  const separateWindows = ["/present", "/preview"];

  onMount(() => {
    if (!separateWindows.some((path) => page.url.pathname.startsWith(path))) bootstrap();
  });
</script>

{@render children()}
