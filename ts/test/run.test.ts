import test from "node:test";
import assert from "node:assert/strict";

import { sh, ShxError } from "../src/index.ts";

const node = process.execPath;

test("text() returns trimmed stdout", async () => {
  const out = await sh`${node} -e ${"process.stdout.write('  hello\\n')"}`.text();
  assert.equal(out, "hello");
});

test("json<T>() parses typed JSON", async () => {
  const data = await sh`${node} -e ${"console.log(JSON.stringify({n:42,ok:true}))"}`.json<{
    n: number;
    ok: boolean;
  }>();
  assert.equal(data.n, 42);
  assert.equal(data.ok, true);
});

test("lines() splits and drops empties", async () => {
  const lines = await sh`${node} -e ${"process.stdout.write('a\\n\\nb\\n')"}`.lines();
  assert.deepEqual(lines, ["a", "b"]);
});

test("non-zero exit throws ShxError with context", async () => {
  await assert.rejects(
    sh`${node} -e ${"process.stderr.write('boom');process.exit(3)"}`.run(),
    (err: unknown) => {
      assert.ok(err instanceof ShxError);
      assert.equal(err.exitCode, 3);
      assert.match(err.stderr, /boom/);
      assert.match(err.message, /boom/);
      return true;
    },
  );
});

test("nothrow() resolves with the failing result", async () => {
  const result = await sh`${node} -e ${"process.exit(7)"}`.nothrow().run();
  assert.equal(result.ok, false);
  assert.equal(result.exitCode, 7);
});

test("allowExitCodes() widens success", async () => {
  const result = await sh`${node} -e ${"process.exit(2)"}`.allowExitCodes(2).run();
  assert.equal(result.ok, true);
  assert.equal(result.exitCode, 2);
});

test("timeout() kills and reports timedOut", async () => {
  await assert.rejects(
    sh`${node} -e ${"setTimeout(()=>{}, 10000)"}`.timeout(150).run(),
    (err: unknown) => {
      assert.ok(err instanceof ShxError);
      assert.equal(err.timedOut, true);
      return true;
    },
  );
});

test("stdin() is piped to the process", async () => {
  const out = await sh`${node} -e ${"let s='';process.stdin.on('data',d=>s+=d);process.stdin.on('end',()=>process.stdout.write(s.toUpperCase()))"}`
    .stdin("abc")
    .text();
  assert.equal(out, "ABC");
});

test("aborted signal rejects", async () => {
  const ctrl = new AbortController();
  ctrl.abort();
  await assert.rejects(sh`${node} -e ${"0"}`.signal(ctrl.signal).run(), ShxError);
});

test("failure to spawn rejects with ShxError", async () => {
  await assert.rejects(sh`definitely-not-a-real-binary-xyz`.run(), ShxError);
});
