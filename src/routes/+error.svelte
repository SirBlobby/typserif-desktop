<script lang="ts">
  import Icon from "@iconify/svelte";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import AppLogo from "#lib/components/AppLogo.svelte";

  const message = $derived(page.error?.message || "Something went wrong.");
  const notFound = $derived(page.status === 404);
</script>

<svelte:head>
  <title>{notFound ? "Page not found" : "Something went wrong"} - Typserif Desktop</title>
</svelte:head>

<main class="flex h-screen flex-col items-center justify-center gap-4 bg-[var(--color-surface-muted)] px-6 text-center text-[var(--color-ink)]">
  <AppLogo sizeClass="h-12 w-12" />
  <div class="flex flex-col gap-1">
    <p class="text-xs font-semibold uppercase tracking-wider text-[var(--color-ink-muted)]">Error {page.status}</p>
    <h1 class="text-xl font-semibold">{notFound ? "This page does not exist" : "Something went wrong"}</h1>
    <p class="max-w-md text-sm text-[var(--color-ink-muted)]">{notFound ? "The app went to a page it does not have." : message}</p>
  </div>
  <div class="flex gap-2">
    <button class="btn btn-primary" onclick={() => goto("/", { replaceState: true })}>
      <Icon icon="ph:house" /> Back to the app
    </button>
    <button class="btn btn-secondary" onclick={() => window.location.reload()}>
      <Icon icon="ph:arrows-clockwise" /> Reload
    </button>
  </div>
  <p class="max-w-md text-xs text-[var(--color-ink-subtle)]">Your files are safe. Everything you saved is on disk.</p>
</main>
