import { invoke } from "@tauri-apps/api/core";

export interface ServerPackage {
  id: string;
  namespace: string;
  name: string;
  description: string | null;
  visibility: string;
  owner_name: string | null;
  latest_version: string | null;
}

export const listServerPackages = () => invoke<ServerPackage[]>("list_server_packages");

export const publishServerPackage = (projectId: string) => invoke<ServerPackage>("publish_server_package", { projectId });

export function serverImportLine(pack: ServerPackage) {
  return `#import "@${pack.namespace}/${pack.name}:${pack.latest_version ?? ""}": *`;
}

export function matchesServerPackage(pack: ServerPackage, query: string) {
  const text = [pack.namespace, pack.name, pack.description ?? "", pack.owner_name ?? ""].join(" ").toLowerCase();
  return query.toLowerCase().split(/\s+/).every((word) => text.includes(word));
}
