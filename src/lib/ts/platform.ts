export function isMac() {
  return typeof navigator !== "undefined" && /mac/i.test(navigator.platform);
}

export function platformKeys(keys: string) {
  if (!isMac()) return keys;
  return keys.replace(/\bCtrl\b/g, "Cmd").replace(/\bAlt\b/g, "Option");
}
