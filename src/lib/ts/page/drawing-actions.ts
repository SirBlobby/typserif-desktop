import { app } from "#lib/ts/state.svelte";
import { createCloudDrawing } from "#lib/ts/drawing/cloud";
import { createDrawingEntry } from "#lib/ts/drawing/local";
import { openCloudDrawing, openLocalDrawing } from "#lib/ts/drawing/open.svelte";
import { guard } from "./dialogs.svelte";
import { currentCloudFolder } from "./cloud-actions";

const BLANK_TEMPLATE = "blank";

export const createDrawing = (title: string, cloud: boolean, template: string) =>
  guard(async () => {
    const chosen = template === BLANK_TEMPLATE ? null : template;
    if (cloud) {
      const created = await createCloudDrawing(title, currentCloudFolder());
      openCloudDrawing(created.id, created.title, "owner", chosen);
    } else {
      const path = await createDrawingEntry(app.currentDir, title);
      openLocalDrawing(path, chosen);
    }
  });
