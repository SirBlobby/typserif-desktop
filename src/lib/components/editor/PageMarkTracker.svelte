<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { activeThreadStore, commentsStore } from "#lib/ts/review/comments";
  import type { MarkSource, PageMarks } from "#lib/ts/preview/page-marks.svelte";
  import { app } from "#lib/ts/state.svelte";

  let { marks, source }: { marks: PageMarks; source: MarkSource } = $props();

  const REFRESH_DELAY_MS = 150;
  let revision = $state(0);

  $effect(() => {
    const { doc, awareness } = source;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const refresh = () => {
      timer ??= setTimeout(() => {
        timer = undefined;
        revision++;
      }, REFRESH_DELAY_MS);
    };
    doc.on("update", refresh);
    awareness.on("change", refresh);
    return () => {
      clearTimeout(timer);
      doc.off("update", refresh);
      awareness.off("change", refresh);
    };
  });

  $effect(() => {
    void revision;
    void app.compiled;
    const comments = $commentsStore;
    const activeThread = $activeThreadStore;
    const current = source;
    untrack(() => marks.update(current, comments, activeThread));
  });

  onDestroy(() => marks.clear());
</script>
