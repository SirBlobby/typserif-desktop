import { IMAGE_EXTENSIONS, FONT_EXTENSIONS } from "#lib/ts/import";
import { parseTimestamp } from "#lib/ts/view-filters";

export type SearchScope = "local" | "cloud";
export type SearchState = "cloud" | "device" | "pending" | "shared";

export interface SearchItem {
  name: string;
  kind: "folder" | "project" | "document" | "drawing" | "file";
  modified: string | null;
  size?: number;
  role?: string | null;
  states: SearchState[];
  tags?: string[];
}

export interface SearchToken {
  key: string;
  value: string;
}

export interface SearchSuggestion {
  label: string;
  description: string;
  icon: string;
  token?: SearchToken;
}

interface SearchFilter {
  key: string;
  description: string;
  icon: string;
  allowsSpaces?: boolean;
  isValid?: (value: string) => boolean;
  scopes: SearchScope[];
  values?: { text: string; description: string }[];
  matches: (item: SearchItem, value: string) => boolean;
}

export const TEXT_FILTER = "doc";

const DAY_MS = 24 * 60 * 60 * 1000;
const BOTH_SCOPES: SearchScope[] = ["local", "cloud"];
const SIZE_UNITS: Record<string, number> = { b: 1, kb: 1024, mb: 1024 ** 2, gb: 1024 ** 3 };
const PERIOD_DAYS: Record<string, number> = { week: 7, month: 30, year: 365 };

function extensionOf(name: string) {
  const dot = name.lastIndexOf(".");
  return dot > 0 ? name.slice(dot + 1).toLowerCase() : "";
}

function matchesType(item: SearchItem, type: string) {
  const extension = extensionOf(item.name);
  if (type === "typst") return item.kind === "document" && extension === "typ";
  if (type === "latex") return item.kind === "document" && extension === "tex";
  if (type === "image") return item.kind === "file" && IMAGE_EXTENSIONS.includes(extension);
  if (type === "font") return item.kind === "file" && FONT_EXTENSIONS.includes(extension);
  if (type === "pdf") return item.kind === "file" && extension === "pdf";
  return item.kind === type;
}

function startOfToday() {
  return new Date().setHours(0, 0, 0, 0);
}

function modifiedWithin(item: SearchItem, period: string) {
  const modified = parseTimestamp(item.modified);
  if (!modified) return false;
  if (period === "today") return modified >= startOfToday();
  return period in PERIOD_DAYS && modified >= Date.now() - PERIOD_DAYS[period] * DAY_MS;
}

function dayRange(value: string) {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return null;
  const start = new Date(`${value}T00:00:00`);
  if (Number.isNaN(start.getTime())) return null;
  const end = new Date(start);
  end.setDate(end.getDate() + 1);
  return { start: start.getTime(), end: end.getTime() };
}

function matchesDate(item: SearchItem, value: string, compare: (modified: number, day: { start: number; end: number }) => boolean) {
  const day = dayRange(value);
  const modified = parseTimestamp(item.modified);
  return day !== null && modified > 0 && compare(modified, day);
}

function parseSize(value: string) {
  const match = /^(\d+(?:\.\d+)?)(b|kb|mb|gb)$/.exec(value);
  return match ? Number(match[1]) * SIZE_UNITS[match[2]] : null;
}

function matchesSize(item: SearchItem, value: string, compare: (size: number, limit: number) => boolean) {
  const limit = parseSize(value);
  return limit !== null && item.kind !== "folder" && item.size !== undefined && compare(item.size, limit);
}

const searchFilters: SearchFilter[] = [
  {
    key: TEXT_FILTER,
    icon: "ph:text-align-left",
    description: "Text inside documents, then press Enter",
    scopes: BOTH_SCOPES,
    allowsSpaces: true,
    matches: () => true,
  },
  {
    key: "type",
    icon: "ph:shapes",
    description: "Kind of item",
    scopes: BOTH_SCOPES,
    values: [
      { text: "document", description: "Documents" },
      { text: "typst", description: "Typst documents" },
      { text: "latex", description: "LaTeX documents" },
      { text: "drawing", description: "Drawings" },
      { text: "project", description: "Projects" },
      { text: "folder", description: "Folders" },
      { text: "file", description: "Other files" },
      { text: "image", description: "Images" },
      { text: "pdf", description: "PDF files" },
      { text: "font", description: "Font files" },
    ],
    matches: matchesType,
  },
  {
    key: "ext",
    icon: "ph:file",
    description: "File extension, such as ext:png",
    scopes: BOTH_SCOPES,
    matches: (item, value) => extensionOf(item.name) === value.replace(/^\./, ""),
  },
  {
    key: "tag",
    icon: "mdi:tag-multiple-outline",
    description: "One of your tags, such as tag:thesis",
    scopes: BOTH_SCOPES,
    allowsSpaces: true,
    matches: (item, value) => item.tags?.includes(value) ?? false,
  },
  {
    key: "is",
    icon: "ph:tag",
    description: "Sync state",
    scopes: BOTH_SCOPES,
    values: [
      { text: "cloud", description: "Linked to the cloud" },
      { text: "device", description: "On this device" },
      { text: "pending", description: "Changes waiting to sync" },
      { text: "shared", description: "Shared with you" },
    ],
    matches: (item, value) => item.states.some((state) => state === value),
  },
  {
    key: "role",
    icon: "ph:key",
    description: "What you may do with a shared item",
    scopes: ["cloud"],
    values: [
      { text: "owner", description: "You own it" },
      { text: "editor", description: "You can edit" },
      { text: "suggester", description: "You can suggest" },
      { text: "viewer", description: "You can only view" },
    ],
    matches: (item, value) => item.role === value,
  },
  {
    key: "modified",
    icon: "ph:clock",
    description: "Modified recently",
    scopes: BOTH_SCOPES,
    values: [
      { text: "today", description: "Today" },
      { text: "week", description: "The last 7 days" },
      { text: "month", description: "The last 30 days" },
      { text: "year", description: "The last 365 days" },
    ],
    matches: modifiedWithin,
  },
  {
    key: "on",
    icon: "ph:calendar-blank",
    isValid: (value) => dayRange(value) !== null,
    description: "Modified on a date, such as on:2026-01-31",
    scopes: BOTH_SCOPES,
    matches: (item, value) => matchesDate(item, value, (modified, day) => modified >= day.start && modified < day.end),
  },
  {
    key: "before",
    icon: "ph:calendar-minus",
    isValid: (value) => dayRange(value) !== null,
    description: "Modified before a date",
    scopes: BOTH_SCOPES,
    matches: (item, value) => matchesDate(item, value, (modified, day) => modified < day.start),
  },
  {
    key: "after",
    icon: "ph:calendar-plus",
    isValid: (value) => dayRange(value) !== null,
    description: "Modified after a date",
    scopes: BOTH_SCOPES,
    matches: (item, value) => matchesDate(item, value, (modified, day) => modified >= day.end),
  },
  {
    key: "larger",
    icon: "ph:arrow-up",
    isValid: (value) => parseSize(value) !== null,
    description: "Larger than a size, such as larger:5mb",
    scopes: ["local"],
    matches: (item, value) => matchesSize(item, value, (size, limit) => size > limit),
  },
  {
    key: "smaller",
    icon: "ph:arrow-down",
    isValid: (value) => parseSize(value) !== null,
    description: "Smaller than a size, such as smaller:500kb",
    scopes: ["local"],
    matches: (item, value) => matchesSize(item, value, (size, limit) => size < limit),
  },
];

function findFilter(key: string, scope: SearchScope) {
  return searchFilters.find((filter) => filter.key === key && filter.scopes.includes(scope));
}

function splitDraft(text: string, scope: SearchScope) {
  const draft = text.trimStart();
  const colon = draft.indexOf(":");
  if (colon < 1) return null;
  const filter = findFilter(draft.slice(0, colon).toLowerCase(), scope);
  return filter ? { filter, value: draft.slice(colon + 1).trim().toLowerCase() } : null;
}

function acceptsValue(filter: SearchFilter, value: string) {
  if (!value) return false;
  if (filter.values) return filter.values.some((allowed) => allowed.text === value);
  return filter.isValid?.(value) ?? true;
}

export function parseToken(text: string, scope: SearchScope, confirmed: boolean): SearchToken | null {
  const draft = splitDraft(text, scope);
  if (!draft || (draft.filter.allowsSpaces && !confirmed)) return null;
  return acceptsValue(draft.filter, draft.value) ? { key: draft.filter.key, value: draft.value } : null;
}

export function matchesSearch(item: SearchItem, tokens: SearchToken[], text: string, scope: SearchScope) {
  if (!tokens.every((token) => findFilter(token.key, scope)?.matches(item, token.value) ?? true)) return false;
  return splitDraft(text, scope) !== null || item.name.toLowerCase().includes(text.trim().toLowerCase());
}

export function searchSuggestions(text: string, scope: SearchScope): SearchSuggestion[] {
  const draft = splitDraft(text, scope);
  if (draft) {
    const { filter, value } = draft;
    return (filter.values ?? [])
      .filter((option) => option.text.startsWith(value))
      .map((option) => ({ label: `${filter.key}:${option.text}`, description: option.description, icon: filter.icon, token: { key: filter.key, value: option.text } }));
  }
  return searchFilters
    .filter((filter) => filter.scopes.includes(scope) && filter.key.startsWith(text.trim().toLowerCase()))
    .map((filter) => ({ label: `${filter.key}:`, description: filter.description, icon: filter.icon }));
}
