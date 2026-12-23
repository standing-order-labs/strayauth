import assert from "node:assert/strict";
import { test } from "node:test";
import { notes } from "./release-notes.mjs";

const changelog = [
  "# Changelog",
  "",
  "## Unreleased",
  "",
  "## 0.1.10 - 2027-02-01",
  "",
  "- Ten.",
  "",
  "## 0.1.1 - 2027-01-01",
  "",
  "First line.",
  "",
  "### Fixed",
  "",
  "- One.",
  "",
].join("\r\n");

test("returns one section without its heading", () => {
  assert.equal(notes(changelog, "0.1.10"), "- Ten.");
  assert.equal(notes(changelog, "0.1.1"), "First line.\n\n### Fixed\n\n- One.");
});

test("does not guess a version", () => {
  assert.throws(() => notes(changelog, "0.1"), /no section for 0\.1/);
  assert.throws(() => notes(changelog, undefined), /no section/);
});

test("refuses an empty section", () => {
  assert.throws(() => notes(changelog, "Unreleased"), /empty/);
});
