#!/usr/bin/env node
import path from "node:path";
import { fileURLToPath } from "node:url";
import { loadSinhalaToken } from "../js/index.mjs";

export async function runMcpServer() {
  const st = await loadSinhalaToken();
  let buffer = "";
  process.stdin.setEncoding("utf8");
  process.stdin.on("data", (chunk) => {
    buffer += chunk;
    while (buffer.length > 0) {
      const hdr = buffer.match(/^Content-Length:\s*(\d+)\r?\n\r?\n/i);
      if (hdr) {
        const len = Number(hdr[1]);
        const start = hdr[0].length;
        if (buffer.length < start + len) return;
        const body = buffer.slice(start, start + len);
        buffer = buffer.slice(start + len);
        const reply = st.mcpHandle(body);
        if (reply) {
          process.stdout.write(`Content-Length: ${Buffer.byteLength(reply, "utf8")}\r\n\r\n${reply}`);
        }
        continue;
      }
      const nl = buffer.indexOf("\n");
      if (nl === -1) return;
      const line = buffer.slice(0, nl).trim();
      buffer = buffer.slice(nl + 1);
      if (!line) continue;
      const reply = st.mcpHandle(line);
      if (reply) process.stdout.write(`${reply}\n`);
    }
  });
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  runMcpServer().catch((err) => {
    console.error(`sinhalatoken-mcp error: ${err.message || err}`);
    process.exit(1);
  });
}
