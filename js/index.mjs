import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const DEFAULT_WASM_PATH = path.join(__dirname, "..", "wasm", "sinhalatoken.wasm");

export async function loadSinhalaToken(wasmPath = DEFAULT_WASM_PATH) {
  const bytes = fs.readFileSync(wasmPath);
  const mod = new WebAssembly.Module(bytes);
  const imports = WebAssembly.Module.imports(mod);
  if (imports.length !== 0) {
    throw new Error(`Expected zero-import WASM module, got ${imports.length} imports`);
  }
  const instance = new WebAssembly.Instance(mod, {});
  const ex = instance.exports;
  const enc = new TextEncoder();
  const dec = new TextDecoder();

  function allocStr(str) {
    const u8 = enc.encode(str);
    const ptr = ex.st_alloc(u8.length);
    if (u8.length > 0) {
      new Uint8Array(ex.memory.buffer, ptr, u8.length).set(u8);
    }
    return [ptr, u8.length];
  }

  function readResult() {
    return dec.decode(new Uint8Array(ex.memory.buffer, ex.st_result_ptr(), ex.st_result_len()));
  }

  function readError() {
    return dec.decode(new Uint8Array(ex.memory.buffer, ex.st_error_ptr(), ex.st_error_len()));
  }

  return {
    exports: ex,
    imports,
    analyze(text) {
      const [ptr, len] = allocStr(String(text));
      try {
        const rc = ex.st_analyze(ptr, len);
        if (rc !== 0) throw new Error(readError());
        return JSON.parse(readResult());
      } finally {
        ex.st_free(ptr, len);
      }
    },
    compare({ sinhala, english, singlish = undefined }) {
      const payload = singlish !== undefined ? { sinhala, english, singlish } : { sinhala, english };
      const [ptr, len] = allocStr(JSON.stringify(payload));
      try {
        const rc = ex.st_compare(ptr, len);
        if (rc !== 0) throw new Error(readError());
        return JSON.parse(readResult());
      } finally {
        ex.st_free(ptr, len);
      }
    },
    benchJson() {
      const rc = ex.st_bench_json();
      if (rc !== 0) throw new Error(readError());
      return JSON.parse(readResult());
    },
    benchMarkdown() {
      const rc = ex.st_bench_markdown();
      if (rc !== 0) throw new Error(readError());
      return readResult();
    },
    mcpHandle(rawMessage) {
      const [ptr, len] = allocStr(rawMessage);
      try {
        const rc = ex.st_mcp_handle(ptr, len);
        if (rc < 0) throw new Error(readError());
        return rc === 0 ? null : readResult();
      } finally {
        ex.st_free(ptr, len);
      }
    },
  };
}
