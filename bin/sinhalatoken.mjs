#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { loadSinhalaToken } from "../js/index.mjs";

function printHelp() {
  console.log(`SinhalaToken v0.1.0 — Sinhala & Singlish LLM Token Tax CLI

USAGE:
  sinhalatoken analyze --text "ආයුබෝවන්"
  sinhalatoken compare --si "..." --en "..." [--singlish "..."]
  sinhalatoken bench [--json]
  echo "..." | sinhalatoken
  sinhalatoken mcp`);
}

function getFlag(args, name) {
  const i = args.indexOf(name);
  return i >= 0 && args[i + 1] !== undefined ? args[i + 1] : undefined;
}

async function main() {
  const args = process.argv.slice(2);
  if (args.length === 0 || args.includes("-h") || args.includes("--help")) {
    printHelp();
    return;
  }
  const cmd = args[0];
  if (cmd === "mcp") {
    const { runMcpServer } = await import("./sinhalatoken-mcp.mjs");
    await runMcpServer();
    return;
  }

  const st = await loadSinhalaToken();
  if (cmd === "bench") {
    if (args.includes("--json")) {
      console.log(JSON.stringify(st.benchJson(), null, 2));
    } else {
      process.stdout.write(st.benchMarkdown());
    }
    return;
  }

  if (cmd === "compare") {
    const si = getFlag(args, "--si") ?? "";
    const en = getFlag(args, "--en") ?? "";
    const sg = getFlag(args, "--singlish");
    console.log(JSON.stringify(st.compare({ sinhala: si, english: en, singlish: sg }), null, 2));
    return;
  }

  if (cmd === "analyze") {
    const text = getFlag(args, "--text") ?? fs.readFileSync(0, "utf8");
    console.log(JSON.stringify(st.analyze(text), null, 2));
    return;
  }

  const stdinText = fs.readFileSync(0, "utf8");
  console.log(JSON.stringify(st.analyze(stdinText), null, 2));
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  main().catch((err) => {
    console.error(`sinhalatoken error: ${err.message || err}`);
    process.exit(1);
  });
}
