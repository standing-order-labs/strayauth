import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { anchors, checkDocs } from "./check-docs.mjs";

function check(files) {
  const root = mkdtempSync(join(tmpdir(), "check-docs-"));
  try {
    for (const [name, text] of Object.entries(files)) {
      mkdirSync(dirname(join(root, name)), { recursive: true });
      writeFileSync(join(root, name), text);
    }
    return checkDocs(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

test("a consistent set of pages has no problems", () => {
  const files = {
    "README.md": "[docs](docs/README.md) and `docs/a.md`",
    "docs/README.md": "[a](a.md#second-part)",
    "docs/a.md": "# A\n\n## Second part\n\n[web](https://example.com)",
  };
  assert.deepEqual(check(files), []);
});

test("broken links, anchors and paths are each reported", () => {
  const problems = check({
    "README.md": "[x](gone.md) [y](b.md#nope) `scripts/gone.sh`",
    "b.md": "# B",
  });
  assert.equal(problems.length, 3);
  assert.match(problems.join("\n"), /broken link gone\.md[\s\S]*no heading for b\.md#nope[\s\S]*scripts\/gone\.sh/);
});

test("a page nobody links to is reported", () => {
  const problems = check({ "docs/README.md": "# Docs", "docs/lost.md": "# Lost" });
  assert.deepEqual(problems, ["docs/lost.md: not reachable from docs/README.md"]);
});

test("code blocks and placeholders are ignored", () => {
  const text = "```md\n[x](gone.md)\n```\n\n`[y](gone.md)` and `docs/<name>.md`";
  assert.deepEqual(check({ "README.md": text }), []);
});

test("anchors follow GitHub's rules", () => {
  const found = anchors("# Why `x`?\n## Same\n## Same\n## A [link](b.md) here");
  assert.deepEqual([...found], ["why-x", "same", "same-1", "a-link-here"]);
});
