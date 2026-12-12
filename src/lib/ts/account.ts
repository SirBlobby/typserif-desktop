import * as api from "#lib/ts/api";
import { clearCloudSpaces } from "#lib/ts/cloud-spaces";
import { closeDrawing } from "#lib/ts/drawing/open.svelte";
import { app, closeTarget, refreshAccount, refreshCloud, refreshEntries, setError, setStatus, updateCustomThemes } from "#lib/ts/state.svelte";

export async function signOut() {
  try {
    await api.cloudLogout();
    app.account = null;
    app.cloudProjects = [];
    await clearCloudSpaces();
    updateCustomThemes([]);
    app.scope = "local";
    app.settings = await api.getSettings();
  } catch (error) {
    setError(error);
  }
}

export async function switchAccount(account: api.SavedAccount) {
  try {
    if (app.view === "editor") await closeTarget();
    if (app.view === "drawing") await closeDrawing();
    await api.cloudSwitchAccount(account.key);
    app.settings = await api.getSettings();
    await refreshAccount();
    await refreshEntries();
    if (app.scope === "cloud") await refreshCloud();
    setStatus(`Switched to ${account.username || account.email}`);
  } catch (error) {
    setError(error);
  }
}

export async function forgetAccount(account: api.SavedAccount) {
  try {
    await api.cloudForgetAccount(account.key);
  } catch (error) {
    setError(error);
  }
}

export function serverName(serverUrl: string) {
  return serverUrl.replace(/^https?:\/\//, "").replace(/\/+$/, "");
}
