import { invoke } from "@tauri-apps/api/core";

export type GitResolution = "ask" | "keep_repository" | "keep_mine";

export type GitProvider = "github" | "gitlab" | "generic" | "ssh";

export interface GitAccount {
  provider: GitProvider;
  server: string;
  username: string;
}

export interface GitAccountRequest extends GitAccount {
  token: string;
}

export interface SshKey {
  public_key: string;
  fingerprint: string;
}

export interface ScannedHostKey {
  host_key: string;
  fingerprint: string;
}

export interface GitLink {
  provider: GitProvider;
  repo_url: string;
  branch: string;
  folder: string;
  username: string | null;
  has_token: boolean;
  can_push: boolean;
  account_username: string | null;
  fingerprint: string | null;
  use_app_key: boolean;
  excluded_paths: string[];
  base_commit: string | null;
  last_synced_at: string | null;
}

export interface GitLinkRequest {
  provider: GitProvider;
  repo_url: string;
  branch: string;
  folder: string;
  username: string;
  token: string;
  host_key: string;
  use_app_key: boolean;
  excluded_paths: string[];
  replace_project_files: boolean;
}

export interface GitPreviewFile {
  path: string;
  size: number | null;
}

export interface GitImportPreview {
  commit: string;
  files: GitPreviewFile[];
  too_large: GitPreviewFile[];
  ignored_count: number;
  total_bytes: number | null;
  replaced: string[];
  removed: string[];
}

export interface GitChange {
  path: string;
  change: "added" | "modified" | "deleted";
}

export interface GitChanges {
  link: GitLink;
  head: string;
  behind: boolean;
  local: GitChange[];
  remote: GitChange[];
  conflicts: string[];
}

export interface GitPullResult {
  link: GitLink;
  updated: string[];
  removed: string[];
  conflicts: string[];
  too_large: string[];
  applied: boolean;
}

export interface GitPushResult {
  link: GitLink;
  commit: string;
  pushed: string[];
}

export interface GitLinkUpdate {
  username?: string;
  token?: string;
  host_key?: string;
  use_app_key?: boolean;
  use_account?: boolean;
  excluded_paths?: string[];
}

export const GIT_SERVERS: Record<GitProvider, { label: string; server: string; tokenPage?: string }> = {
  github: { label: "GitHub", server: "github.com", tokenPage: "https://github.com/settings/personal-access-tokens/new" },
  gitlab: { label: "GitLab", server: "gitlab.com", tokenPage: "https://gitlab.com/-/user_settings/personal_access_tokens" },
  generic: { label: "Other Git server", server: "" },
  ssh: { label: "SSH", server: "" },
};

export const gitAccounts = () => invoke<GitAccount[]>("git_accounts");
export const connectGit = (request: GitAccountRequest) => invoke<GitAccount>("git_connect", { request });
export const disconnectGit = (provider: GitProvider, server: string) => invoke<void>("git_disconnect", { provider, server });

export const savedSshKey = () => invoke<SshKey | null>("git_ssh_key");
export const createSshKey = () => invoke<SshKey>("git_create_ssh_key");
export const deleteSshKey = () => invoke<void>("git_delete_ssh_key");
export const scanHostKey = (repoUrl: string, useAppKey: boolean) =>
  invoke<ScannedHostKey>("git_scan_host_key", { repoUrl, useAppKey });

export const gitLinkStatus = (path: string) => invoke<GitLink | null>("git_link_status", { path });
export const gitLinkedProjects = () => invoke<string[]>("git_linked_projects");
export const previewGitLink = (path: string, request: GitLinkRequest) =>
  invoke<GitImportPreview>("git_preview_link", { path, request });
export const createGitLink = (path: string, request: GitLinkRequest) =>
  invoke<GitLink>("git_create_link", { path, request });
export const updateGitLink = (path: string, update: GitLinkUpdate) =>
  invoke<GitLink>("git_update_link", { path, update });
export const deleteGitLink = (path: string) => invoke<void>("git_delete_link", { path });
export const gitChanges = (path: string) => invoke<GitChanges>("git_changes", { path });
export const pullGit = (path: string, resolution: GitResolution = "ask") =>
  invoke<GitPullResult>("git_pull", { path, resolution });
export const pushGit = (path: string, message: string, paths: string[]) =>
  invoke<GitPushResult>("git_push", { path, message, paths });

export const previewGitImport = (request: GitLinkRequest) =>
  invoke<GitImportPreview>("git_preview_import", { request });
export const importGitProject = (parent: string, name: string, request: GitLinkRequest) =>
  invoke<string>("git_import_project", { parent, name, request });

export function shortCommit(commit: string | null): string {
  return commit ? commit.slice(0, 7) : "";
}

export function isSshAddress(repoUrl: string): boolean {
  const address = repoUrl.trim();
  return address.startsWith("ssh://") || (!address.includes("://") && address.includes(":"));
}

export function repositoryName(repoUrl: string): string {
  const address = repoUrl.trim().replace(/\/+$/, "").replace(/\.git$/, "");
  const path = isSshAddress(address) && !address.includes("://")
    ? address.slice(address.indexOf(":") + 1)
    : address.split("://")[1]?.split("/").slice(1).join("/") ?? "";
  return path.split("/").pop() ?? "";
}

export function serverName(address: string): string {
  return address.replace(/^https:\/\//, "");
}

function serverOf(repoUrl: string): string {
  try {
    const url = new URL(repoUrl.trim());
    return `${url.protocol}//${url.host.replace(/^www\./, "")}`;
  } catch {
    return "";
  }
}

export function detectProvider(repoUrl: string): GitProvider {
  if (isSshAddress(repoUrl)) return "ssh";
  const server = serverOf(repoUrl);
  if (server.endsWith("//github.com")) return "github";
  if (server.endsWith("//gitlab.com")) return "gitlab";
  return "generic";
}

export function accountFor(accounts: GitAccount[], provider: GitProvider, repoUrl: string): GitAccount | null {
  const server = serverOf(repoUrl);
  return accounts.find((account) => account.provider === provider && serverOf(account.server) === server) ?? null;
}

export function parseExcludedPaths(text: string): string[] {
  return text
    .split("\n")
    .map((line) => line.trim())
    .filter((line) => line.length > 0);
}

export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}
