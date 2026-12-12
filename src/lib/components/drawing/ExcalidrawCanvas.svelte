<script lang="ts">
  import { onMount } from "svelte";
  import type { SceneElement } from "#lib/ts/drawing/elements";
  import type { DrawingExporter, DrawingFile, Scene, ShapeLibrary } from "#lib/ts/drawing/scene";
  import type { DrawingSession } from "#lib/ts/drawing/session";

  interface Props {
    initialScene: Promise<Scene>;
    session: DrawingSession | null;
    library: ShapeLibrary;
    canEdit: boolean;
    dark: boolean;
    onchange: (elements: readonly SceneElement[]) => void;
    onready: (exporter: DrawingExporter) => void;
  }

  let { initialScene, session, library, canEdit, dark, onchange, onready }: Props = $props();

  const WHITE_BACKGROUND = { exportBackground: true, viewBackgroundColor: "#ffffff" };

  let host: HTMLDivElement;
  let render: (() => void) | null = null;

  $effect(() => {
    void canEdit;
    void dark;
    render?.();
  });

  onMount(() => {
    let root: { render(node: unknown): void; unmount(): void } | null = null;
    let disposed = false;
    (window as unknown as { EXCALIDRAW_ASSET_PATH: string }).EXCALIDRAW_ASSET_PATH = "/excalidraw/";

    (async () => {
      const [react, reactDom, excalidraw] = await Promise.all([
        import("react"),
        import("react-dom/client"),
        import("@excalidraw/excalidraw"),
      ]);
      await import("@excalidraw/excalidraw/index.css");
      if (disposed) return;

      const quiet = { captureUpdate: excalidraw.CaptureUpdateAction?.NEVER };
      const recorded = { captureUpdate: excalidraw.CaptureUpdateAction?.IMMEDIATELY };
      let api: any = null;
      const visible = () => api.getSceneElements() as SceneElement[];

      const exporter: DrawingExporter = {
        async svg() {
          const svg = await excalidraw.exportToSvg({ elements: visible(), appState: WHITE_BACKGROUND, files: api.getFiles() } as any);
          return svg.outerHTML;
        },
        async png() {
          return excalidraw.exportToBlob({ elements: visible(), appState: WHITE_BACKGROUND, files: api.getFiles(), mimeType: "image/png" } as any);
        },
        sceneJson() {
          return JSON.stringify(
            { type: "excalidraw", version: 2, source: "typserif", elements: visible(), appState: { viewBackgroundColor: "#ffffff" }, files: api.getFiles() },
            null,
            2,
          );
        },
        importShapes(shapes) {
          const elements = excalidraw.convertToExcalidrawElements(shapes as any, { regenerateIds: true });
          api.updateScene({ elements: [...api.getSceneElementsIncludingDeleted(), ...elements], ...recorded });
          api.scrollToContent(undefined, { fitToContent: true });
        },
        importScene(text) {
          const scene = JSON.parse(text) as Partial<Scene>;
          api.addFiles(Object.values(scene.files ?? {}));
          api.updateScene({ elements: [...api.getSceneElementsIncludingDeleted(), ...(scene.elements ?? [])], ...recorded });
        },
        isEmpty() {
          return visible().length === 0;
        },
      };

      root = reactDom.createRoot(host);
      render = () =>
        root?.render(
          react.createElement(excalidraw.Excalidraw, {
            excalidrawAPI: (instance: any) => {
              if (api) return;
              api = instance;
              if (session) {
                const live = session;
                initialScene.then(() =>
                  live.attach({
                    sceneElements: () => api.getSceneElementsIncludingDeleted(),
                    replaceElements: (elements) => api.updateScene({ elements, ...quiet }),
                    addFiles: (files) => api.addFiles(files),
                    showCollaborators: (collaborators) => api.updateScene({ collaborators }),
                  }),
                );
              }
              initialScene.then(() => onready(exporter));
            },
            onChange: (elements: readonly SceneElement[], _appState: unknown, files: Record<string, DrawingFile>) => {
              if (!canEdit) return;
              if (session) {
                if (session.synced) session.sceneChanged(elements, files);
                return;
              }
              onchange(elements);
            },
            onPointerUpdate: ({ pointer, button }: { pointer: { x: number; y: number }; button: "up" | "down" }) => {
              session?.pointerMoved(pointer, button, api?.getAppState().selectedElementIds ?? {});
            },
            initialData: initialScene.then((scene) => ({ ...scene, scrollToContent: true, libraryItems: library.items })),
            onLibraryChange: (items: readonly unknown[]) => library.save(items),
            isCollaborating: session !== null,
            viewModeEnabled: !canEdit,
            theme: dark ? "dark" : "light",
            UIOptions: { canvasActions: { loadScene: false, saveToActiveFile: false } },
          } as any),
        );
      render();
    })();

    return () => {
      disposed = true;
      render = null;
      root?.unmount();
    };
  });
</script>

<div bind:this={host} class="h-full w-full"></div>
