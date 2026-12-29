// Uji logika polling dashboard dengan fetch dan DOM tiruan, tanpa server atau npm.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");
const { test } = require("node:test");

test("dashboard mempertahankan data saat putus dan mengganti baris setelah restart", async () => {
  const html = fs.readFileSync(path.join(__dirname, "../ui/index.html"), "utf8");
  const script = html.match(/<script>([\s\S]*?)<\/script>/)[1];
  const nodes = new Map();
  const rows = [];
  const liveBody = {
    contains() { return false; },
    replaceChildren() { rows.length = 0; },
    insertRow() {
      const cells = [];
      rows.push(cells);
      return { insertCell() {
        const cell = { append(button) { cell.button = button; } };
        cells.push(cell);
        return cell;
      } };
    },
  };
  const document = {
    getElementById(id) {
      if (id === "live-rows") return liveBody;
      if (!nodes.has(id)) nodes.set(id, {});
      return nodes.get(id);
    },
    createElement() { return { setAttribute() {} }; },
  };
  let state = { session_id: "a", host: "127.0.0.1", udp_port: 29999, push: 0, pull: 0, total: 0, rows: [] };
  let next;
  let httpStatus = 200;
  const context = { document, setTimeout(fn) { next = fn; }, async fetch() {
    if (!state) throw Error("offline");
    return { ok: httpStatus === 200, status: httpStatus, json: async () => state };
  } };
  await vm.runInNewContext(script, context);
  assert.equal(nodes.get("empty").hidden, false);
  assert.match(nodes.get("info").textContent, /127\.0\.0\.1:29999/);
  assert.match(nodes.get("last").textContent, /Belum ada kontak/);
  const snapshot = { ...state, total: 1, rows: [{ id: 1, time: 123, eui: "0000000000000001" }] };
  state = snapshot;
  await next();
  assert.equal(rows[0][2].textContent, "0000000000000001");
  assert.equal(rows[0][0].button.disabled, true);
  state = { ...snapshot, rows: [{ ...snapshot.rows[0], frame: { parse_status: "malformed" } }] };
  await next();
  assert.equal(rows[0][0].button.disabled, false);
  httpStatus = 503;
  state = { code: "UNAVAILABLE" };
  await next();
  assert.match(nodes.get("status").textContent, /terputus/);
  assert.equal(nodes.get("total").textContent, 1);
  assert.equal(rows[0][2].textContent, "0000000000000001");
  httpStatus = 200;
  state = null;
  await next();
  assert.match(nodes.get("status").textContent, /terputus/);
  assert.equal(rows[0][2].textContent, "0000000000000001");
  state = { ...snapshot, session_id: "b", rows: [{ id: 1, time: 124, eui: "0000000000000002" }] };
  await next();
  assert.equal(nodes.get("status").textContent, "Dashboard terhubung");
  assert.equal(rows[0][2].textContent, "0000000000000002");
});
