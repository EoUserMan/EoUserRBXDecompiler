// JTE Luau bytecode engine running locally in a Web Worker.
import init, { run } from "./jte/lua_decompiler_web.js";

let lastPanic = null;
globalThis.__luaDecompilerPanic = (message) => { lastPanic = message; };
const ready = init();

self.onmessage = async ({ data: { id, bytes, mode = "decompile", flatten = false } }) => {
  try {
    await ready;
  } catch (error) {
    postMessage({ id, ok: false, fatal: true, error: `Could not load JTE WebAssembly: ${error}` });
    return;
  }

  lastPanic = null;
  const started = performance.now();
  try {
    const output = run(new Uint8Array(bytes), mode, flatten);
    postMessage({ id, ok: true, output, ms: performance.now() - started });
  } catch (error) {
    const fatal = lastPanic !== null || error instanceof WebAssembly.RuntimeError || error instanceof RangeError;
    let message = lastPanic ?? error?.message ?? String(error);
    if (error instanceof RangeError) {
      message = `Browser stack limit reached: ${error.message}`;
    }
    postMessage({ id, ok: false, fatal, error: message });
  }
};
