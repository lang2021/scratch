import { invoke } from "@tauri-apps/api/core";

export const CHINESE_FONT_ALIAS = "Scratch Chinese Text";

// Han ideographs, Bopomofo, and punctuation used in Chinese text.
// Limit the alias so an installed family that contains Latin glyphs cannot replace the preset.
const chineseUnicodeRange = [
  "U+3000-303F", "U+3100-312F", "U+31A0-31BF", "U+3400-4DBF", "U+4E00-9FFF",
  "U+F900-FAFF", "U+FF01-FF60", "U+FFE0-FFE6", "U+20000-2FA1F", "U+30000-3FFFF",
].join(", ");

export async function loadChineseFont(family: string): Promise<FontFace[]> {
  const names = await invoke<{ regular: string; bold: string | null } | null>(
    "get_local_font_faces", { family },
  );
  if (!names) return [];

  const loadFace = (name: string, weight: string) =>
    new FontFace(CHINESE_FONT_ALIAS, `local("${CSS.escape(name)}")`, {
      unicodeRange: chineseUnicodeRange,
      weight,
    }).load();

  const regular = await loadFace(names.regular, "400");
  const bold = names.bold ? await loadFace(names.bold, "700").catch(() => null) : null;
  return bold ? [regular, bold] : [regular];
}
