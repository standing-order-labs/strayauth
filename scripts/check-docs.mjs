#!/usr/bin/env node
// Checks the Markdown files in this repository:
//   1. relative links point to files that exist, and #anchors to headings that exist;
//   2. file paths written in backticks exist;
//   3. every page under docs/ can be reached from docs/README.md.
// Usage: node scripts/check-docs.mjs [ROOT]
import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const SKIP = new Set([".git", "node_modules", "target", "test_snapshots"]);
// A path in backticks is checked when it starts with one of these.
const TOP_LEVEL = /^(contracts|crates|docs|scripts|demo|\.github)\//;

export function markdownFiles(root, dir = root) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    if (SKIP.has(entry.name)) return [];
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return markdownFiles(root, path);
    return entry.name.endsWith(".md") ? [path] : [];
  });
}

const withoutFences = (text) => text.replace(/^(```|~~~)[\s\S]*?^\1/gm, "");

/** The anchor GitHub gives a heading. Repeated headings get -1, -2 and so on. */
export function anchors(text) {
  const seen = new Map();
  const found = new Set();
  for (const [, heading] of withoutFences(text).matchAll(/^#{1,6}\s+(.+?)\s*#*$/gm)) {
    const base = heading
      .replace(/\[([^\]]*)\]\([^)]*\)/g, "$1")
      .toLowerCase()
      .replace(/[^\p{L}\p{N}\s_-]/gu, "")
      .replace(/\s/g, "-");
    const count = seen.get(base) ?? 0;
    seen.set(base, count + 1);
    found.add(count === 0 ? base : `${base}-${count}`);
  }
  return found;
}

const links = (text) =>
  [...withoutFences(text).replace(/`[^`\n]*`/g, "").matchAll(/\]\(<?([^)\s>]+)>?(?:\s+"[^"]*")?\)/g)].map(
    (match) => match[1],
  );

const pathsInBackticks = (text) =>
  [...withoutFences(text).matchAll(/`([^`\s]+)`/g)]
    .map((match) => match[1].replace(/:\d+$/, ""))
    .filter((path) => TOP_LEVEL.test(path) && !/[<>*{}]/.test(path));

export function checkDocs(root) {
  const base = resolve(root);
  const problems = [];
  const reached = new Map();
  const files = markdownFiles(base);
  for (const file of files) {
    const name = relative(base, file).split(sep).join("/");
    const text = readFileSync(file, "utf8");
    reached.set(file, []);
    for (const link of links(text)) {
      if (/^[a-z][a-z0-9+.-]*:/i.test(link)) continue;
      const [path, anchor] = link.split("#");
      const target = path ? resolve(dirname(file), decodeURIComponent(path)) : file;
      if (!existsSync(target)) {
        problems.push(`${name}: broken link ${link}`);
        continue;
      }
      reached.get(file).push(target);
      const isPage = target.endsWith(".md") && statSync(target).isFile();
      if (anchor && isPage && !anchors(readFileSync(target, "utf8")).has(anchor)) {
        problems.push(`${name}: no heading for ${link}`);
      }
    }
    for (const path of pathsInBackticks(text)) {
      if (!existsSync(join(base, path))) problems.push(`${name}: no such path ${path}`);
    }
  }
  problems.push(...unreachable(base, files, reached));
  return problems;
}

function unreachable(base, files, reached) {
  const index = join(base, "docs", "README.md");
  if (!existsSync(index)) return [];
  const seen = new Set();
  const queue = [index];
  while (queue.length > 0) {
    const file = queue.pop();
    if (seen.has(file)) continue;
    seen.add(file);
    queue.push(...(reached.get(file) ?? []));
  }
  return files
    .filter((file) => file.startsWith(join(base, "docs") + sep) && !seen.has(file))
    .map((file) => `${relative(base, file).split(sep).join("/")}: not reachable from docs/README.md`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(resolve(process.argv[1])).href) {
  const problems = checkDocs(process.argv[2] ?? ".");
  for (const problem of problems) console.error(problem);
  console.log(problems.length === 0 ? "Docs are consistent." : `${problems.length} problem(s)`);
  process.exit(problems.length === 0 ? 0 : 1);
}
