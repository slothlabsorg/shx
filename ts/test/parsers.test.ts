import test from "node:test";
import assert from "node:assert/strict";

import { parsers } from "../src/index.ts";

test("columns splits aligned tables", () => {
  const out = "NAME   READY  STATUS\nweb    1/1    Running\napi    0/1    Pending\n";
  assert.deepEqual(parsers.columns(out), [
    ["NAME", "READY", "STATUS"],
    ["web", "1/1", "Running"],
    ["api", "0/1", "Pending"],
  ]);
});

test("match returns the first capture group or null", () => {
  const version = parsers.match(/version (\d+\.\d+\.\d+)/);
  assert.equal(version("git version 2.43.0"), "2.43.0");
  assert.equal(version("no version here"), null);
});

test("csv handles quotes, embedded commas, and newlines", () => {
  const csv = 'name,note\n"Doe, John","say ""hi""\nthere"\nplain,value';
  assert.deepEqual(parsers.csv(csv), [
    ["name", "note"],
    ["Doe, John", 'say "hi"\nthere'],
    ["plain", "value"],
  ]);
});

test("csv flushes a final row without trailing newline", () => {
  assert.deepEqual(parsers.csv("a,b,c"), [["a", "b", "c"]]);
});

test("lines drops blank lines", () => {
  assert.deepEqual(parsers.lines("a\n\r\nb\n"), ["a", "b"]);
});
