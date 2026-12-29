// SPDX-License-Identifier: Apache-2.0
"use strict";
(async () => {
  const secret = location.hash.slice(1);
  history.replaceState(null, "", "/");
  const element = id => document.getElementById(id);
  const button = element("approve"), ack = element("ack");
  const status = (key, fallback) => {
    element("status").setAttribute("data-i18n", key);
    element("status").textContent = fallback;
  };
  const bytes = value => new TextEncoder().encode(value);
  const exactKeys = (value, keys) => value !== null && typeof value === "object" && !Array.isArray(value)
    && Object.keys(value).length === keys.length && keys.every(key => Object.hasOwn(value, key));
  const fail = () => { throw new Error("Replacement review rejected."); };
  const post = async (path, body) => {
    const serialized = JSON.stringify(body);
    if (bytes(serialized).length > 32768) fail();
    const response = await fetch(path, {method:"POST", mode:"same-origin", cache:"no-store", credentials:"omit",
      referrerPolicy:"same-origin", headers:{"Content-Type":"application/json", "X-OpenKNX-Session":secret}, body:serialized});
    if (!response.ok) fail();
    // The loopback broker also enforces its response bound before transmission.
    const text = await response.text();
    if (bytes(text).length > 65536) fail();
    return JSON.parse(text);
  };
  const decode = value => {
    if (typeof value !== "string" || !/^[A-Za-z0-9_-]{1,4096}$/.test(value) || value.length % 4 === 1) fail();
    return Uint8Array.from(atob(value.replace(/-/g,"+").replace(/_/g,"/")), c => c.charCodeAt(0));
  };
  const encode = value => {
    if (!(value instanceof ArrayBuffer) || value.byteLength > 16384) fail();
    return btoa(String.fromCharCode(...new Uint8Array(value))).replace(/\+/g,"-").replace(/\//g,"_").replace(/=+$/g,"");
  };
  const sha256 = async text => Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes(text))),
    byte => byte.toString(16).padStart(2,"0")).join("");
  try {
    if (location.origin !== "http://localhost:15300" || !/^[0-9a-f]{64}$/.test(secret)
        || !window.isSecureContext || !navigator.credentials || !crypto.subtle) fail();
    const ready = await post("/ceremony", {});
    if (!exactKeys(ready, ["schema", "status", "physical_authorization", "proposal_digest", "proposal", "effects", "recovery", "expires_at_utc_seconds", "options"])
        || ready.schema !== 1 || ready.status !== "replacement_ready" || ready.physical_authorization !== false
        || typeof ready.proposal_digest !== "string" || !/^[0-9a-f]{64}$/.test(ready.proposal_digest)
        || !Number.isSafeInteger(ready.expires_at_utc_seconds)
        || !exactKeys(ready.options, ["publicKey"])) fail();
    for (const [field, limit] of [["proposal", 32768], ["effects", 8192], ["recovery", 8192]]) {
      const text = ready[field];
      if (typeof text !== "string" || !text.trim() || bytes(text).length > limit
          || /[\u0000-\u0009\u000b-\u001f\u007f-\u009f\u061c\u200e\u200f\u202a-\u202e\u2066-\u2069]/u.test(text)) fail();
    }
    const operation = /^glass_lite_replacement\.v1 proposal_only id=[0-9a-f]{32} expires_utc_seconds=([0-9]+)\n/.exec(ready.proposal);
    const hashes = ready.proposal.split("\n").filter(line => line.startsWith("effects_sha256="));
    const firmware = ready.proposal.split("\n").filter(line => line.startsWith("installed_firmware="));
    if (firmware.length !== 1) fail();
    const observation = /^installed_firmware=([A-Za-z0-9._+-]{1,32}) firmware_record_sha256=([0-9a-f]{64})$/.exec(firmware[0]);
    if (!observation || !/[0-9]/.test(observation[1]) || /^0+$/.test(observation[2])) fail();
    if (!operation || hashes.length !== 1 || ready.expires_at_utc_seconds > Number(operation[1])) fail();
    const evidence = /^effects_sha256=([0-9a-f]{64}) recovery_sha256=([0-9a-f]{64})$/.exec(hashes[0]);
    if (!evidence || await sha256(ready.proposal) !== ready.proposal_digest
        || await sha256(ready.effects) !== evidence[1] || await sha256(ready.recovery) !== evidence[2]) fail();
    const publicKey = ready.options.publicKey;
    if (!publicKey || publicKey.userVerification !== "required" || publicKey.rpId !== "localhost"
        || !Array.isArray(publicKey.allowCredentials) || publicKey.allowCredentials.length < 1 || publicKey.allowCredentials.length > 16) fail();
    publicKey.challenge = decode(publicKey.challenge);
    for (const credential of publicKey.allowCredentials) {
      if (credential.type !== "public-key") fail();
      credential.id = decode(credential.id);
    }
    const start = Date.now(), monotonicStart = performance.now();
    const remaining = ready.expires_at_utc_seconds * 1000 - start;
    const displayed = {proposal:ready.proposal, effects:ready.effects, recovery:ready.recovery,
      digest:ready.proposal_digest, deadline:String(ready.expires_at_utc_seconds),
      "deadline-utc":new Date(ready.expires_at_utc_seconds * 1000).toISOString()};
    const intact = () => {
      if (Date.now() < start || Date.now() >= ready.expires_at_utc_seconds * 1000
          || performance.now() - monotonicStart >= remaining || !ack.checked
          || Object.entries(displayed).some(([id, text]) => element(id).textContent !== text)) fail();
    };
    if (remaining <= 0) fail();
    for (const [id, text] of Object.entries(displayed)) element(id).textContent = text;
    ack.checked = false; ack.disabled = false; button.disabled = true;
    let used = false, acknowledged = false;
    ack.addEventListener("change", event => {
      acknowledged = event.isTrusted && ack.checked;
      button.disabled = used || !acknowledged;
    });
    status("replacement.review", "Review every field, acknowledge authorization, then approve the replacement with your passkey.");
    button.addEventListener("click", async event => {
      if (used) return;
      used = true; button.disabled = true; ack.disabled = true;
      let submitted = false;
      try {
        if (!event.isTrusted || !acknowledged) fail();
        intact();
        // Keep this call synchronous in the fresh user action.
        const credential = await navigator.credentials.get({publicKey});
        intact();
        if (!credential || credential.type !== "public-key" || typeof credential.id !== "string" || credential.id.length > 4096) fail();
        const response = {clientDataJSON:encode(credential.response.clientDataJSON),
          authenticatorData:encode(credential.response.authenticatorData), signature:encode(credential.response.signature),
          userHandle:credential.response.userHandle == null ? null : encode(credential.response.userHandle)};
        const serialized = {id:credential.id, rawId:encode(credential.rawId), type:credential.type, response,
          extensions:credential.getClientExtensionResults()};
        const body = {credential:serialized};
        if (bytes(JSON.stringify(body)).length > 32768) fail();
        intact();
        submitted = true;
        const result = await post("/finish", body);
        if (!exactKeys(result, ["schema", "status", "proposal_digest"]) || result.schema !== 1
            || result.status !== "replacement_recorded" || result.proposal_digest !== ready.proposal_digest) fail();
        status("replacement.recorded", "Replacement review recorded. This does not establish physical execution or success. Do not retry automatically.");
      } catch (_) {
        status(submitted ? "replacement.uncertain" : "replacement.rejected", submitted
          ? "Replacement recording outcome is uncertain. Device changes may have started. Inspect protected evidence and do not retry automatically. Physical state is not established."
          : "Replacement review stopped before submission. No replacement review was submitted. Start a new protected session after inspection.");
      }
    }, {once:true});
  } catch (_) {
    button.disabled = true; ack.disabled = true;
    status("replacement.unavailable", "Private replacement review unavailable, invalid or expired. No replacement review was submitted.");
  }
})();
