import type { CloudSpace } from "#lib/ts/api";

const DEFAULT_TEAM_ICON = "ph:users-four";

export function teamIcon(space: CloudSpace) {
  return space.icon && /^mdi:[a-z0-9-]+$/.test(space.icon) ? space.icon : DEFAULT_TEAM_ICON;
}

export function teamColor(space: CloudSpace) {
  return space.color && /^#[0-9a-f]{6}$/i.test(space.color) ? space.color : null;
}
