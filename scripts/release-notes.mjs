// Print the changelog section of one version, for the text of its GitHub release.
// Usage: node scripts/release-notes.mjs 0.1.0
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

/** The section's text without its heading. Throws when there is none or it is empty. */
export function notes(changelog, version) {
  const lines = changelog.split(/\r?\n/);
  const start = lines.findIndex((line) => line.startsWith("## ") && line.split(/\s+/)[1] === version);
  if (start < 0) throw new Error(`CHANGELOG.md has no section for ${version}`);
  const length = lines.slice(start + 1).findIndex((line) => line.startsWith("## "));
  const end = length < 0 ? lines.length : start + 1 + length;
  const text = lines.slice(start + 1, end).join("\n").trim();
  if (!text) throw new Error(`the section for ${version} is empty`);
  return text;
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  try {
    console.log(notes(readFileSync(new URL("../CHANGELOG.md", import.meta.url), "utf8"), process.argv[2]));
  } catch (error) {
    console.error(error.message);
    process.exit(1);
  }
}
