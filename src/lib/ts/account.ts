import * as api from "#lib/ts/api";
import { clearCloudSpaces } from "#lib/ts/cloud-spaces";
import { app, setError } from "#lib/ts/state.svelte";

export async function signOut() {
  try {
    await api.cloudLogout();
    app.account = null;
    app.cloudProjects = [];
    await clearCloudSpaces();
    app.scope = "local";
    app.settings = await api.getSettings();
  } catch (error) {
    setError(error);
  }
}
