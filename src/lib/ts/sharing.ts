import { invoke } from "@tauri-apps/api/core";

export type ShareKind = "document" | "project" | "folder";

export interface ShareItem {
  kind: ShareKind;
  id: string;
  name: string;
}

export interface Collaborator {
  id: string;
  user_id: string;
  username: string;
  email: string;
  role: string;
}

export interface TeamAccess {
  team_name: string;
  members: { user_id: string; username: string; email: string | null; team_role: string }[];
}

export interface ItemOwner {
  user_id: string;
  username: string;
  email: string | null;
}

export interface ShareInfo {
  is_owner: boolean;
  can_manage?: boolean;
  owner?: ItemOwner | null;
  pending_transfer: { to_username: string } | null;
  team: TeamAccess | null;
}

export interface LinkStatus {
  public_role: string | null;
  requires_password: boolean;
  expires_at: string | null;
  expired: boolean;
}

export interface LinkSettings {
  public_role: string;
  password?: string;
  remove_password?: boolean;
  expires_at: string;
}

export const shareRoles = [
  { value: "editor", label: "Editor" },
  { value: "suggester", label: "Suggester" },
  { value: "viewer", label: "Viewer" },
];

export const fetchShareInfo = ({ kind, id }: ShareItem) => invoke<ShareInfo>("cloud_share_info", { kind, id });

export const fetchCollaborators = ({ kind, id }: ShareItem) => invoke<Collaborator[]>("cloud_collaborators", { kind, id });

export const inviteCollaborator = ({ kind, id }: ShareItem, email: string, role: string) =>
  invoke<Collaborator>("cloud_invite", { kind, id, email, role });

export const removeCollaborator = ({ kind, id }: ShareItem, collaboratorId: string) =>
  invoke<void>("cloud_remove_collaborator", { kind, id, collaboratorId });

export const fetchLinkStatus = ({ kind, id }: ShareItem) => invoke<LinkStatus | null>("cloud_link_status", { kind, id });

export const saveLinkSettings = ({ kind, id }: ShareItem, settings: LinkSettings) =>
  invoke<LinkStatus>("cloud_save_link", { kind, id, settings });

export function itemUrl(serverUrl: string, { kind, id }: ShareItem) {
  if (kind === "folder") return null;
  return `${serverUrl.replace(/\/+$/, "")}/${kind === "document" ? "doc" : "project"}/${id}`;
}

export function toLocalInputValue(timestamp: string | null): string {
  if (!timestamp) return "";
  const date = new Date(`${timestamp.replace(" ", "T")}Z`);
  if (Number.isNaN(date.getTime())) return "";
  return new Date(date.getTime() - date.getTimezoneOffset() * 60000).toISOString().slice(0, 16);
}

export function fromLocalInputValue(value: string): string {
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? "" : date.toISOString();
}
