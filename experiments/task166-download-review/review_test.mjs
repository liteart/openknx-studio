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

function deviceReady() {
  const ready = syntheticReady();
  ready.schema = 2;
  ready.status = "device_replacement_ready";
  const steps = Array.from({length:54}, (_, i) => String(i).padStart(2,"0") + " synthetic");
  steps[3] = "03 authorize_once external_input required_level=0";
  steps[50] = "50 basic_restart expect=transport_ack";
  const plan = ["glass_lite_plan.v2 physical_device fork=" + "b".repeat(40),
    "archive=synthetic", "startup_s=3 synthetic",
    "path=complete_required cemi_min=55 retry=never after_dispatch=stop_quarantine_no_rollback", ...steps, ""];
  const preview = plan.slice();
  preview[0] = "glass_lite_plan.v1 offline_only fork=" + "b".repeat(40);
  preview[7] = "03 authorize_once external_input simulator_level=0";
  const old = ready.proposal.split("\n");
  ready.proposal = [old[0].replace("v1 proposal_only", "v2 physical_device"),
    "gateway=10.18.3.9:3671 path=knxnetip_udp_direct target=1.1.1 profile=BE-GTL4Tx.01", old[2],
    "purpose=temporary_toggle replace_all_links=true transmit_object=0 group=1/2/3 feedback=false",
    "recover=operator_ets_only automatic_retry=false automatic_rollback=false", old[1],
    "before=loaded,loaded,loaded before_image_sha256=" + hash("initial") + " planned_image_sha256=" + hash("planned"),
    "plan_sha256=" + hash(preview.join("\n")),
    "risks=loss_of_existing_functions device_restart=true automatic_retry=false automatic_rollback=false quarantine_on_uncertainty=true",
    "approval_required=true access_established=false authorization=external_once required_level=0 recovery=operator_ets_only", ...plan].join("\n");
  ready.proposal_digest = hash(ready.proposal);
  return ready;
}

async function simulate(input, {credential = syntheticCredential, prompt, finish, initialTime, origin = "http://localhost:15300", secret = "a".repeat(64)} = {}) {
  const ready = structuredClone(input);
  const elements = new Map(["handoff", "status", "approve", "ack", "ack-text", "warning", "proposal", "effects", "recovery", "digest", "deadline", "deadline-utc"].map(id => [id, {
    disabled:true, checked:false, textContent:"", listeners:new Map(), attributes:new Map(),
    scrollIntoView() { this.scrolled = true; },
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
    assert.match(source, /Approving authorizes the displayed application download, replacement of all links and device restart/);
    assert.match(source, /no automatic restoration or retry/);
  });
  test("literal review, acknowledgement and single synchronous click produce exact bounded finish body", async () => {
    const ready = syntheticReady(), h = await simulate(ready);
    assert.equal(h.prompts, 0);
    assert.equal(h.requests.length, 1);
    assert.match(h.elements.get("warning").textContent, /rehearsal/);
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
  test("device review shows the terminal step beside approval, then brings it into view", async () => {
    assert.match(html, /id="handoff"[^<]*<\/strong><\/p>\s*<label><input id="ack"/);
    const ready = deviceReady();
    let pending;
    const h = await simulate(ready, {finish:async h => {
      pending = h.elements.get("handoff").attributes.get("data-i18n");
      return {schema:2, status:"device_replacement_recorded", proposal_digest:ready.proposal_digest};
    }});
    const hint = h.elements.get("handoff");
    assert.equal(hint.attributes.get("data-i18n"), "replacement.device.prepare");
    assert.match(hint.textContent, /Terminal.*passkey.*automatically/i);
    h.acknowledge(); await h.click();
    assert.equal(pending, "replacement.device.sending");
    assert.equal(hint.attributes.get("data-i18n"), "replacement.device.return");
    assert.equal(hint.scrolled, true);
    assert.match(hint.textContent, /Terminal now.*device_input[.]prompt.*Return/);
    assert.match(hint.textContent, /hidden.*at most 30 seconds/i);
    assert.match(hint.textContent, /do not retry/i);
    assert.equal(h.requests.length, 2);
    assert.equal(h.elements.get("approve").disabled, true);
  });
  test("a delayed device receipt cannot restart the prompt window or resubmit", async () => {
    const ready = deviceReady();
    let release;
    const receipt = new Promise(resolve => { release = resolve; });
    let arrived;
    const submitted = new Promise(resolve => { arrived = resolve; });
    const h = await simulate(ready, {finish:async () => { arrived(); return receipt; }});
    const hint = h.elements.get("handoff");
    h.acknowledge();
    const pending = h.click();
    await submitted;
    assert.equal(hint.attributes.get("data-i18n"), "replacement.device.sending");
    assert.equal(h.elements.get("approve").disabled, true);
    h.setTime((ready.expires_at_utc_seconds + 60) * 1000);
    h.setMonotonic(3600000);
    await h.click();
    release({schema:2, status:"device_replacement_recorded", proposal_digest:ready.proposal_digest});
    await pending;
    assert.match(hint.textContent, /Only at device_input[.]prompt.*from the prompt.*session ended.*do not retry/i);
    assert.equal(h.elements.get("approve").disabled, true);
    assert.equal(h.prompts, 1);
    assert.deepEqual(h.requests.map(request => request.path), ["/ceremony", "/finish"]);
  });
  test("rehearsal never instructs terminal entry", async () => {
    const h = await simulate(syntheticReady());
    assert.equal(h.elements.get("handoff").textContent, "");
    h.acknowledge(); await h.click();
    assert.equal(h.elements.get("handoff").textContent, "");
  });
  for (const phase of ["before prompt", "after prompt"]) test("rejects altered device handoff " + phase, async () => {
    const change = h => { h.elements.get("handoff").textContent = "changed"; };
    const h = await simulate(deviceReady(), phase === "after prompt" ? {prompt:async h => {
      change(h); return browserCredential(syntheticCredential);
    }} : {});
    h.acknowledge();
    if (phase === "before prompt") change(h);
    await h.click(); stopped(h);
    assert.equal(h.requests.length, 1);
    assert.equal(h.elements.get("handoff").textContent, "");
    assert.equal(h.elements.get("status").scrolled, true);
  });
  for (const fault of ["passkey", "reply", "digest"]) test("no entry instruction after failed device " + fault, async () => {
    const reject = async () => { throw new Error("private"); };
    const h = await simulate(deviceReady(), fault === "passkey" ? {prompt:reject}
      : {finish:fault === "reply" ? reject : async () => ({schema:2, status:"device_replacement_recorded", proposal_digest:"0".repeat(64)})});
    h.acknowledge(); await h.click();
    assert.equal(h.elements.get("handoff").textContent, "");
    assert.equal(h.elements.get("status").scrolled, true);
    assert.equal(h.elements.get("status").attributes.get("data-i18n"),
      fault === "passkey" ? "replacement.rejected" : "replacement.uncertain");
  });
  test("physical proposal requires explicit device review and a matching receipt", async () => {
    const ready = deviceReady();
    const h = await simulate(ready, {finish:async () => ({
      schema:2, status:"device_replacement_recorded", proposal_digest:ready.proposal_digest,
    })});
    assert.match(h.elements.get("warning").textContent, /physical device/);
    assert.match(h.elements.get("ack-text").textContent, /authorize/);
    assert.match(h.elements.get("approve").textContent, /device/);
    assert.equal(h.elements.get("proposal").textContent, ready.proposal);
    h.acknowledge(); await h.click();
    assert.equal(h.prompts, 1);
    assert.equal(h.elements.get("status").attributes.get("data-i18n"), "replacement.recorded");
    const wrong = await simulate(ready);
    wrong.acknowledge(); await wrong.click();
    assert.equal(wrong.elements.get("status").attributes.get("data-i18n"), "replacement.uncertain");
  });
  for (const [name, mutate] of [
    ["rehearsal envelope", r => { r.status = "replacement_ready"; r.schema = 1; }],
    ["wrong version", r => { r.schema = 1; }],
    ["rehearsal marker", r => { r.proposal = r.proposal.replace("v2 physical_device", "v1 proposal_only"); }],
    ["old plan", r => { r.proposal = r.proposal.replace("plan.v2 physical_device", "plan.v1 offline_only"); }],
    ["second purpose", r => { r.proposal += syntheticReady().proposal; }],
    ["repeated plan", r => { r.proposal += r.proposal.split("\n").find(s => s.startsWith("glass_lite_plan.")) + "\n"; }],
    ["wrong access policy", r => { r.proposal = r.proposal.replace("required_level=0", "simulator_level=0"); }],
    ["repeated authorization", r => { r.proposal += "03 authorize_once external_input required_level=0\n"; }],
    ["missing step", r => { r.proposal = r.proposal.replace("44 synthetic\n", ""); }],
    ["reordered steps", r => { r.proposal = r.proposal.replace("44 synthetic", "45 synthetic"); }],
    ["changed payload with original plan digest", r => { r.proposal = r.proposal.replace("44 synthetic", "44 changed"); }],
    ["hidden risk", r => { r.proposal = r.proposal.replace("quarantine_on_uncertainty=true", ""); }],
    ["wrong approval policy", r => { r.proposal = r.proposal.replace("approval_required=true", "approval_required=false"); }],
    ["missing plan digest", r => { r.proposal = r.proposal.replace(/^plan_sha256=.*\n/m, ""); }],
  ]) test("rejects device review with " + name, async () => {
    const ready = deviceReady(); mutate(ready); ready.proposal_digest = hash(ready.proposal);
    const h = await simulate(ready); h.acknowledge(); await h.click();
    assert.equal(h.prompts, 0);
    assert.equal(h.elements.get("status").attributes.get("data-i18n"), "replacement.unavailable");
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
  for (const field of ["proposal", "effects", "recovery", "digest", "deadline", "deadline-utc", "warning", "ack-text", "approve"]) {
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
