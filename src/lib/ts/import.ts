import { open } from "@tauri-apps/plugin-dialog";
import { pandocImportExtensions } from "#lib/ts/export-formats";

export const IMAGE_EXTENSIONS = ["png", "jpg", "jpeg", "gif", "svg", "webp"];
export const FONT_EXTENSIONS = ["ttf", "otf", "ttc", "otc"];
export const DATA_EXTENSIONS = ["bib", "csl", "json", "yaml", "yml", "csv", "toml"];

export type PickKind = "all" | "assets" | "images" | "fonts" | "convertible" | "archives" | "drawings" | "documents";

const SINGLE_FILE_KINDS: PickKind[] = ["archives", "drawings", "documents"];

export async function pickFiles(kind: PickKind = "all"): Promise<string[]> {
  const filters =
    kind === "drawings"
      ? [{ name: "Excalidraw drawing", extensions: ["excalidraw", "json"] }]
      : kind === "documents"
      ? [{ name: "Word file or Notion export", extensions: ["docx", "zip"] }]
      : kind === "archives"
      ? [{ name: "ZIP archive", extensions: ["zip"] }]
      : kind === "convertible"
      ? [{ name: "Word, LaTeX, Markdown or HTML", extensions: pandocImportExtensions }]
      : kind === "images"
        ? [{ name: "Images", extensions: IMAGE_EXTENSIONS }]
        : kind === "fonts"
          ? [{ name: "Fonts", extensions: FONT_EXTENSIONS }]
          : kind === "assets"
            ? [
                {
                  name: "Images and fonts",
                  extensions: [...IMAGE_EXTENSIONS, ...FONT_EXTENSIONS],
                },
                { name: "Images", extensions: IMAGE_EXTENSIONS },
                { name: "Fonts", extensions: FONT_EXTENSIONS },
              ]
            : [
                {
                  name: "Typst files",
                  extensions: ["typ", "tex", ...DATA_EXTENSIONS, ...IMAGE_EXTENSIONS, ...FONT_EXTENSIONS],
                },
              ];

  const selected = await open({ multiple: !SINGLE_FILE_KINDS.includes(kind), filters });

  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}
