import { writable } from "svelte/store";
import { openUrl } from "@tauri-apps/plugin-opener";
import { reviewRequest } from "./review/client";
import { app, linkedDocument, linkedProject, openTarget } from "./state.svelte";

export interface NotificationItem {
  id: string;
  kind: "mention" | "assigned" | "reply" | "comment" | "shared";
  summary: string;
  preview: string | null;
  path: string;
  created_at: string;
  read: boolean;
}

const POLL_INTERVAL_MS = 60_000;

export const notificationsStore = writable<NotificationItem[]>([]);
export const unreadNotificationsStore = writable(0);

export async function refreshUnread() {
  if (!app.account) return;
  try {
    unreadNotificationsStore.set(await reviewRequest<number>("GET", "/notifications/unread"));
  } catch {}
}

export async function loadNotifications() {
  try {
    const list = await reviewRequest<{ items: NotificationItem[]; unread: number }>("GET", "/notifications");
    notificationsStore.set(list.items);
    unreadNotificationsStore.set(list.unread);
  } catch {}
}

export async function markRead(ids?: string[]) {
  await reviewRequest("POST", "/notifications/read", { ids: ids ?? null }).catch(() => {});
  notificationsStore.update((items) => items.map((item) => (!ids || ids.includes(item.id) ? { ...item, read: true } : item)));
  unreadNotificationsStore.update((count) => (ids ? Math.max(0, count - ids.length) : 0));
}

export function watchNotifications(): () => void {
  refreshUnread();
  const timer = setInterval(refreshUnread, POLL_INTERVAL_MS);
  return () => clearInterval(timer);
}

export async function openNotification(item: NotificationItem) {
  const match = /^\/(doc|drawing|project)\/([^/?]+)/.exec(item.path);
  const local = match ? (match[1] === "project" ? linkedProject(match[2]) : linkedDocument(match[2])) : null;
  if (local) {
    await openTarget(local.path);
    return;
  }
  const server = app.settings?.server_url?.replace(/\/$/, "");
  if (server) await openUrl(`${server}${item.path}`).catch(() => {});
}
