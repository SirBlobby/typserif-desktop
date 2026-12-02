import type { FileEntry } from "#lib/ts/api";
import { fuzzyMatch } from "./slash/fuzzy-match";
import { rankCommands } from "./slash/slash-commands";
import type { SlashCommand } from "./slash/slash-command-types";
import type { SlashConfig } from "./slash/slash-session";

export type PaletteItem = { kind: "file"; id: string } | { kind: "command"; id: string; command: SlashCommand };

export function paletteItems(files: FileEntry[], openTabs: string[], config: SlashConfig | null, query: string): PaletteItem[] {
  const search = query.trim();
  if (search.startsWith("/")) {
    if (!config) return [];
    return rankCommands(config.fileKind, config.context, search.slice(1).trimStart(), false).map(({ command }) => ({
      kind: "command",
      id: command.id,
      command,
    }));
  }

  const paths = files.filter((file) => !file.is_dir).map((file) => file.path);
  if (!search) {
    const recent = openTabs.filter((path) => paths.includes(path));
    return [...recent, ...paths.filter((path) => !recent.includes(path))].map((path) => ({ kind: "file", id: path }));
  }
  return paths
    .map((path) => ({ path, score: fuzzyMatch(search, path)?.score ?? null }))
    .filter((result): result is { path: string; score: number } => result.score !== null)
    .sort((first, second) => second.score - first.score)
    .map(({ path }) => ({ kind: "file", id: path }));
}
