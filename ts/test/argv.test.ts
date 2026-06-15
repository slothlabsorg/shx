import test from "node:test";
import assert from "node:assert/strict";

import { sh } from "../src/index.ts";

test("tokenizes static text on whitespace", () => {
  assert.deepEqual(sh`git  rev-parse   HEAD`.argv, ["git", "rev-parse", "HEAD"]);
});

test("interpolated value is always exactly one argument", () => {
  const evil = "a; rm -rf / $(whoami)";
  assert.deepEqual(sh`echo ${evil}`.argv, ["echo", "a; rm -rf / $(whoami)"]);
});

test("value adjacent to static text joins into one token", () => {
  assert.deepEqual(sh`app --name=${"my app"}`.argv, ["app", "--name=my app"]);
  assert.deepEqual(sh`${"pre"}-fix`.argv, ["pre-fix"]);
});

test("arrays expand to multiple arguments", () => {
  assert.deepEqual(sh`grep x ${["a.ts", "b.ts"]}`.argv, ["grep", "x", "a.ts", "b.ts"]);
});

test("numbers and booleans stringify", () => {
  assert.deepEqual(sh`retry ${3} --verbose ${true}`.argv, ["retry", "3", "--verbose", "true"]);
});

test("null/undefined interpolation throws", () => {
  assert.throws(() => sh`echo ${null}`, TypeError);
  assert.throws(() => sh`echo ${undefined}`, TypeError);
});

test("object interpolation throws", () => {
  assert.throws(() => sh`echo ${{ a: 1 } as unknown}`, TypeError);
});
