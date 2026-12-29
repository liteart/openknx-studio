// SPDX-License-Identifier: Apache-2.0
// Offline simulated DOM/WebAuthn only. Never opens a browser or connection.
import assert from "node:assert/strict";
import { webcrypto, createHash } from "node:crypto";
import { mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { execFile } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import vm from "node:vm";

const source = await readFile(new URL("./review.js", import.meta.url), "utf8");
const html = await readFile(new URL("./review.html", import.meta.url), "utf8");
const hash = text => createHash("sha256").update(text).digest("hex");
const syntheticCredential = {id:"AQID", rawId:"AQID", type:"public-key", response:{
  clientDataJSON:"BAUG", authenticatorData:"BwgJ", signature:"CgsM", userHandle:null}, extensions:{}};
const arrayBuffer = value => Uint8Array.from(Buffer.from(value, "base64url")).buffer;
const browserCredential = serialized => ({id:serialized.id, rawId:arrayBuffer(serialized.rawId), type:serialized.type,
  response:Object.fromEntries(Object.entries(serialized.response).map(([key, value]) => [key, value === null ? null : arrayBuffer(value)])),
  getClientExtensionResults:() => serialized.extensions ?? {}});
function syntheticReady(now = Date.now()) {
  const effects = "Synthetic effects: <b>literal</b> all old links removed.\n";
  const recovery = "Synthetic manual ETS recovery. No automatic restore.\n";
  const expires_at_utc_seconds = Math.floor(now / 1000) + 60;
  const proposal = `glass_lite_replacement.v1 proposal_only id=${"1".repeat(32)} expires_utc_seconds=${expires_at_utc_seconds + 60}\n`
    + `effects_sha256=${hash(effects)} recovery_sha256=${hash(recovery)}\n`
    + `installed_firmware=test-1.0 firmware_record_sha256=${hash("synthetic")}\nSynthetic proposal.\n`;
  return {schema:1, status:"replacement_ready", physical_authorization:false, proposal_digest:hash(proposal),
    proposal, effects, recovery, expires_at_utc_seconds, options:{publicKey:{challenge:"DQ4P", rpId:"localhost",
      allowCredentials:[{type:"public-key", id:"AQID"}], userVerification:"required", timeout:60000}}};
}

async function simulate(input, {credential = syntheticCredential, prompt, finish, initialTime, origin = "http://localhost:15300", secret = "a".repeat(64)} = {}) {
  const ready = structuredClone(input);
  const elements = new Map(["status", "approve", "ack", "proposal", "effects", "recovery", "digest", "deadline", "deadline-utc"].map(id => [id, {
    disabled:true, checked:false, textContent:"", listeners:new Map(), attributes:new Map(),
    setAttribute(key, value) { this.attributes.set(key, value); },
    addEventListener(event, callback) { this.listeners.set(event, callback); },
  }]));
  let cleared = false, active = false, prompts = 0, now = initialTime, mono = 0;
  const requests = [];
  const harness = {elements, requests, get prompts() { return prompts; },
    setTime(value) { now = value; }, setMonotonic(value) { mono = value; },
    acknowledge(value = true, isTrusted = true) {
      elements.get("ack").checked = value;
      elements.get("ack").listeners.get("change")?.({isTrusted});
    },
    async click(isTrusted = true) {
      active = true;
      const pending = elements.get("approve").listeners.get("click")?.({isTrusted});
      active = false;
      await pending;
    },
  };
  const context = vm.createContext({location:{origin, hash:"#" + secret},
    history:{replaceState(_state, _title, path) { assert.equal(path, "/"); cleared = true; }},
    document:{getElementById:id => elements.get(id)}, window:{isSecureContext:true},
    crypto:webcrypto, TextEncoder, ArrayBuffer, Uint8Array, Date:class extends Date { static now() { return now ?? Date.now(); } }, performance:{now:() => mono},
    atob:value => Buffer.from(value, "base64").toString("binary"), btoa:value => Buffer.from(value, "binary").toString("base64"),
    navigator:{credentials:{get({publicKey}) {
      assert.equal(active, true, "prompt must start synchronously in click");
      assert.equal(publicKey.userVerification, "required");
      assert.deepEqual(Buffer.from(publicKey.challenge), Buffer.from(input.options.publicKey.challenge, "base64url"));
      assert.equal(publicKey.allowCredentials.length, input.options.publicKey.allowCredentials.length);
      publicKey.allowCredentials.forEach((entry, index) => assert.deepEqual(Buffer.from(entry.id), Buffer.from(input.options.publicKey.allowCredentials[index].id, "base64url")));
      for (const id of ["proposal", "effects", "recovery"]) assert.equal(elements.get(id).textContent, input[id]);
      prompts++;
      return prompt ? prompt(harness) : Promise.resolve(browserCredential(credential));
    }}},
    async fetch(path, options) {
      assert.equal(cleared, true);
      assert.equal(options.method, "POST");
      assert.equal(options.mode, "same-origin");
      assert.equal(options.cache, "no-store");
      assert.equal(options.credentials, "omit");
      assert.equal(options.referrerPolicy, "same-origin");
      assert.equal(options.headers["X-OpenKNX-Session"], secret);
      assert.equal(options.headers["Content-Type"], "application/json");
      assert.ok(["/ceremony", "/finish"].includes(path));
      requests.push({path, body:options.body});
      if (path === "/ceremony") assert.equal(options.body, "{}");
      const result = path === "/ceremony" ? ready : finish ? await finish(harness) : {schema:1, status:"replacement_recorded", proposal_digest:input.proposal_digest};
      return {ok:true, text:async () => JSON.stringify(result)};
    },
  });
  await vm.runInContext(source, context);
  return harness;
}

if (process.argv[2] === "--roundtrip") {
  // Private fixture mode: no test runner, fixture contents or exception details in output.
  try {
    if (process.argv.length !== 4) throw new Error();
    const directory = process.argv[3];
    const boundedJson = async name => {
      const data = await readFile(join(directory, name));
      if (data.length > 65536) throw new Error();
      return JSON.parse(data.toString("utf8"));
    };
    const ready = await boundedJson("ready.json"), credential = await boundedJson("assertion.json");
    const harness = await simulate(ready, {credential, finish:async h => {
      await writeFile(join(directory, "submission.json"), h.requests[1].body, {flag:"wx", mode:0o600});
      await writeFile(join(directory, "submitted"), "", {flag:"wx", mode:0o600});
      // Rust supplies the receipt after durable journal creation. Never synthesize it here.
      const chunks = [];
      let size = 0;
      for await (const chunk of process.stdin) {
        size += chunk.length;
        if (size > 1024) throw new Error();
        chunks.push(chunk);
      }
      return JSON.parse(Buffer.concat(chunks).toString("utf8"));
    }});
    if (harness.elements.get("ack").disabled || harness.prompts !== 0) throw new Error();
    harness.acknowledge();
    await harness.click();
    if (harness.prompts !== 1 || harness.requests.length !== 2 || harness.requests[1].path !== "/finish"
        || harness.elements.get("status").attributes.get("data-i18n") !== "replacement.recorded") throw new Error();
  } catch (_) {
    process.stderr.write("Offline replacement page roundtrip failed. Private contents omitted.\n");
    process.exitCode = 1;
  }
} else {
  const { default:test } = await import("node:test");
  const stopped = harness => assert.equal(harness.elements.get("status").attributes.get("data-i18n"), "replacement.rejected");
  test("page uses external same-origin script without inline active content", () => {
    assert.match(html, /name="referrer" content="same-origin"/);
    assert.match(html, /<script src="\/browser.js" defer><\/script>/);
    assert.doesNotMatch(html, /<style|style=|\son\w+=|<script(?! src="\/browser.js")/);
    assert.match(html, /Approving authorizes the displayed application download, replacement of all links and device restart/);
    assert.match(html, /no automatic restoration or retry/);
  });
  test("literal review, acknowledgement and single synchronous click produce exact bounded finish body", async () => {
    const ready = syntheticReady(), h = await simulate(ready);
    assert.equal(h.prompts, 0);
    assert.equal(h.requests.length, 1);
    assert.equal(h.elements.get("approve").disabled, true);
    for (const id of ["proposal", "effects", "recovery"]) assert.equal(h.elements.get(id).textContent, ready[id]);
    assert.equal(h.elements.get("digest").textContent, ready.proposal_digest);
    assert.equal(h.elements.get("deadline").textContent, String(ready.expires_at_utc_seconds));
    h.acknowledge();
    assert.equal(h.elements.get("approve").disabled, false);
    await h.click(); await h.click();
    assert.equal(h.prompts, 1);
    assert.deepEqual(h.requests.map(request => request.path), ["/ceremony", "/finish"]);
    assert.deepEqual(JSON.parse(h.requests[1].body), {credential:syntheticCredential});
    assert.equal(h.elements.get("status").attributes.get("data-i18n"), "replacement.recorded");
    assert.match(h.elements.get("status").textContent, /does not establish physical execution or success/);
  });
  for (const [name, mutate] of [
    ["missing firmware", r => { r.proposal = r.proposal.replace(/^installed_firmware=.*\n/m, ""); r.proposal_digest = hash(r.proposal); }],
    ["duplicate firmware", r => { r.proposal += r.proposal.split("\n")[2] + "\n"; r.proposal_digest = hash(r.proposal); }],
    ["invalid firmware", r => { r.proposal = r.proposal.replace("test-1.0", "unknown"); r.proposal_digest = hash(r.proposal); }],
    ["empty firmware pin", r => { r.proposal = r.proposal.replace(hash("synthetic"), "0".repeat(64)); r.proposal_digest = hash(r.proposal); }],
    ["wrong operation", r => { r.proposal = r.proposal.replace("glass_lite_replacement", "property_write"); r.proposal_digest = hash(r.proposal); }],
    ["changed proposal", r => { r.proposal += "changed"; }],
    ["changed effects", r => { r.effects += "changed"; }],
    ["changed recovery", r => { r.recovery += "changed"; }],
    ["uppercase digest", r => { r.proposal_digest = r.proposal_digest.toUpperCase(); }],
    ["extra ready field", r => { r.extra = true; }],
    ["physical authorization", r => { r.physical_authorization = true; }],
    ["wrong schema", r => { r.schema = 2; }],
    ["wrong ready status", r => { r.status = "assertion_ready"; }],
    ["expired", r => { r.expires_at_utc_seconds = 1; }],
    ["noninteger deadline", r => { r.expires_at_utc_seconds += 0.5; }],
    ["deadline exceeds proposal", r => { r.expires_at_utc_seconds += 1000; }],
    ["preferred UV", r => { r.options.publicKey.userVerification = "preferred"; }],
    ["wrong RP", r => { r.options.publicKey.rpId = "example.invalid"; }],
    ["missing credentials", r => { r.options.publicKey.allowCredentials = []; }],
    ["bad challenge", r => { r.options.publicKey.challenge = "!"; }],
    ["oversized effects", r => { r.effects = "a".repeat(8193); }],
    ["hidden controls", r => { r.recovery += "\u202e"; }],
    ["duplicate hash line", r => { r.proposal += r.proposal.split("\n")[1] + "\n"; r.proposal_digest = hash(r.proposal); }],
  ]) test(`rejects ${name} before enabling review`, async () => {
    const ready = syntheticReady(); mutate(ready);
    const h = await simulate(ready);
    assert.equal(h.elements.get("ack").disabled, true);
    assert.equal(h.elements.get("approve").disabled, true);
    assert.equal(h.prompts, 0);
    assert.equal(h.requests.length, 1);
  });
  for (const options of [{origin:"http://127.0.0.1:15300"}, {secret:"invalid"}]) test("rejects nonprivate bootstrap before fetch", async () => {
    const h = await simulate(syntheticReady(), options);
    assert.equal(h.requests.length, 0);
  });
  for (const step of ["ack", "click"]) test("rejects scripted " + step, async () => {
    const h = await simulate(syntheticReady());
    h.acknowledge(true, step !== "ack");
    await h.click(step !== "click");
    stopped(h); assert.equal(h.prompts, 0); assert.equal(h.requests.length, 1);
  });
  test("click without acknowledgement does not prompt", async () => {
    const h = await simulate(syntheticReady()); await h.click();
    stopped(h); assert.equal(h.prompts, 0); assert.equal(h.requests.length, 1);
  });
  for (const field of ["proposal", "effects", "recovery", "digest", "deadline", "deadline-utc"]) {
    for (const phase of ["before prompt", "after prompt"]) test(`rejects changed ${field} ${phase}`, async () => {
      const h = await simulate(syntheticReady(), phase === "after prompt" ? {prompt:async h => {
        h.elements.get(field).textContent += "changed"; return browserCredential(syntheticCredential);
      }} : {});
      h.acknowledge();
      if (phase === "before prompt") h.elements.get(field).textContent += "changed";
      await h.click(); stopped(h);
      assert.equal(h.prompts, phase === "before prompt" ? 0 : 1);
      assert.equal(h.requests.length, 1);
    });
  }
  for (const phase of ["before prompt", "after prompt"]) test(`rejects expiry ${phase}`, async () => {
    const now = Date.now(), ready = syntheticReady(now);
    const expire = h => h.setTime(ready.expires_at_utc_seconds * 1000);
    const h = await simulate(ready, {initialTime:now, ...(phase === "after prompt" ? {prompt:async h => { expire(h); return browserCredential(syntheticCredential); }} : {})});
    h.acknowledge(); if (phase === "before prompt") expire(h);
    await h.click(); stopped(h); assert.equal(h.requests.length, 1);
  });
  for (const [name, mutate] of [["clock rollback", h => h.setTime(1)], ["monotonic expiry", h => h.setMonotonic(120000)]]) test(name, async () => {
    const h = await simulate(syntheticReady()); h.acknowledge(); mutate(h); await h.click(); stopped(h); assert.equal(h.prompts, 0);
  });
  test("denial is terminal and does not submit", async () => {
    const h = await simulate(syntheticReady(), {prompt:async () => { throw new Error("private error must not appear"); }});
    h.acknowledge(); await h.click(); await h.click(); stopped(h);
    assert.equal(h.prompts, 1); assert.equal(h.requests.length, 1);
    assert.doesNotMatch(h.elements.get("status").textContent, /private error/);
  });
  test("oversized credential stops before submission", async () => {
    const credential = structuredClone(syntheticCredential); credential.extensions = {large:"a".repeat(32768)};
    const h = await simulate(syntheticReady(), {credential}); h.acknowledge(); await h.click(); stopped(h);
    assert.equal(h.requests.length, 1);
  });
  for (const finish of [async () => { throw new Error("private"); }, async () => ({schema:1, status:"replacement_recorded", proposal_digest:"0".repeat(64)}),
    async () => ({schema:1, status:"replacement_recorded", proposal_digest:"0".repeat(64), physical_success:true})]) test("lost or invalid finish reply remains uncertain", async () => {
    const h = await simulate(syntheticReady(), {finish}); h.acknowledge(); await h.click();
    assert.equal(h.requests.length, 2);
    assert.equal(h.elements.get("status").attributes.get("data-i18n"), "replacement.uncertain");
    assert.doesNotMatch(h.elements.get("status").textContent, /private/);
    assert.match(h.elements.get("status").textContent, /do not retry automatically/);
  });
  test("private roundtrip writes exact credential exclusively without logging contents", async () => {
    const directory = await mkdtemp(join(tmpdir(), "replacement-review-test-"));
    const ready = syntheticReady();
    const run = () => {
      const result = promisify(execFile)(process.execPath, [fileURLToPath(import.meta.url), "--roundtrip", directory], {timeout:10000});
      result.child.stdin.end(JSON.stringify({schema:1,status:"replacement_recorded",proposal_digest:ready.proposal_digest}));
      return result;
    };
    try {
      await writeFile(join(directory, "ready.json"), JSON.stringify(ready), {mode:0o600});
      await writeFile(join(directory, "assertion.json"), JSON.stringify(syntheticCredential), {mode:0o600});
      const result = await run();
      assert.equal(result.stdout, ""); assert.equal(result.stderr, "");
      const submission = await readFile(join(directory, "submission.json"), "utf8");
      assert.equal(submission, JSON.stringify({credential:syntheticCredential}));
      assert.equal((await stat(join(directory, "submission.json"))).mode & 0o777, 0o600);
      await assert.rejects(run(), error => {
        assert.equal(error.stdout, "");
        assert.equal(error.stderr, "Offline replacement page roundtrip failed. Private contents omitted.\n");
        return true;
      });
      assert.equal(await readFile(join(directory, "submission.json"), "utf8"), submission);
      await writeFile(join(directory, "ready.json"), "private malformed fixture contents");
      await assert.rejects(run(), error => {
        assert.equal(error.stdout, "");
        assert.equal(error.stderr, "Offline replacement page roundtrip failed. Private contents omitted.\n");
        return true;
      });
    } finally { await rm(directory, {recursive:true, force:true}); }
  });
}
