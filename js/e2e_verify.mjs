import assert from "node:assert/strict";
import path from "node:path";
import { spawn, spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { loadSinhalaToken } from "./index.mjs";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.join(__dirname, "..");
const CLI = path.join(ROOT, "bin", "sinhalatoken.mjs");
const MCP = path.join(ROOT, "bin", "sinhalatoken-mcp.mjs");

let passed = 0;
async function test(name, fn) {
  await fn();
  passed += 1;
  console.log(`PASS [${passed}] ${name}`);
}

await test("Zero-import WASM & Sinhala script breakdown", async () => {
  const st = await loadSinhalaToken();
  assert.equal(st.imports.length, 0);
  const res = st.analyze("ප්‍රශස්ත කරන්න");
  assert.ok(res.sinhala_chars > 0);
  assert.ok(res.zwj_count >= 1, "Expected ZWJ conjunct count >= 1 for ප්‍ර");
  assert.ok(res.sinhala_hal_kirima >= 1);
  assert.ok(res.bytes_per_char > 2.5);
});

await test("Token tax multiplier Sinhala vs English & Singlish", async () => {
  const st = await loadSinhalaToken();
  const cmp = st.compare({
    english: "Hello, how are you doing today?",
    singlish: "Ayubowan, oyaata adha kohomadha?",
    sinhala: "ආයුබෝවන්, ඔයාට අද කොහොමද?",
  });
  assert.ok(cmp.tax_multiplier_claude > 3.0, `Expected >3x tax, got ${cmp.tax_multiplier_claude}x`);
  assert.ok(cmp.sinhala.est_tokens_claude > cmp.singlish.est_tokens_claude);
  assert.ok(cmp.sinhala.claude_sonnet_per_1k_usd > cmp.english.claude_sonnet_per_1k_usd);
});

await test("Built-in benchmark corpus (JSON & Markdown)", async () => {
  const st = await loadSinhalaToken();
  const rows = st.benchJson();
  assert.equal(rows.length, 3);
  const md = st.benchMarkdown();
  assert.ok(md.includes("# SinhalaToken Benchmark"));
  assert.ok(md.includes("Code Review"));
});

await test("CLI bench & analyze E2E", () => {
  const b = spawnSync(process.execPath, [CLI, "bench", "--json"], { encoding: "utf8" });
  assert.equal(b.status, 0);
  assert.equal(JSON.parse(b.stdout).length, 3);

  const a = spawnSync(process.execPath, [CLI, "analyze", "--text", "ආයුබෝවන්"], { encoding: "utf8" });
  assert.equal(a.status, 0);
  assert.ok(JSON.parse(a.stdout).sinhala_chars > 0);
});

await test("Child-process stdio MCP JSON-RPC 2.0 server", async () => {
  const child = spawn(process.execPath, [MCP], { stdio: ["pipe", "pipe", "pipe"] });
  let buf = "";
  const lines = [];
  child.stdout.setEncoding("utf8");
  child.stdout.on("data", (d) => {
    buf += d;
    let i;
    while ((i = buf.indexOf("\n")) >= 0) {
      const line = buf.slice(0, i).trim();
      buf = buf.slice(i + 1);
      if (line) lines.push(JSON.parse(line));
    }
  });
  const send = (m) => child.stdin.write(`${JSON.stringify(m)}\n`);
  send({ jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2024-11-05" } });
  send({ jsonrpc: "2.0", id: 2, method: "tools/list" });
  send({ jsonrpc: "2.0", id: 3, method: "tools/call", params: { name: "sinhalatoken_bench", arguments: {} } });
  const deadline = Date.now() + 5000;
  while (lines.length < 3 && Date.now() < deadline) {
    await new Promise((r) => setTimeout(r, 25));
  }
  child.kill();
  assert.equal(lines.length, 3);
  assert.equal(lines[0].result.serverInfo.name, "sinhalatoken-mcp");
  assert.equal(lines[1].result.tools.length, 3);
  assert.equal(JSON.parse(lines[2].result.content[0].text).length, 3);
});

console.log(`\nALL ${passed}/5 SINHALATOKEN E2E TESTS PASSED`);
