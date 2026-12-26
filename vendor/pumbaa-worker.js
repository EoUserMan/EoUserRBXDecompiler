// Second, independent Luau bytecode engine. It runs locally in a Web Worker.
import init, { decompile, disassemble, info } from "./pumbaa/pumbaa_luau_web.js";

let lastPanic = null;
globalThis.__pumbaaDecompilerPanic = (message) => { lastPanic = message; };
const ready = init();

self.onmessage = async ({ data: { id, bytes, mode = "decompile" } }) => {
  try {
    await ready;
  } catch (error) {
    postMessage({ id, ok: false, fatal: true, error: `Could not load LuauCore WebAssembly: ${error}` });
    return;
  }

  lastPanic = null;
  try {
    const input = new Uint8Array(bytes);
    let output;
    if (mode === "decompile") output = decompile(input);
    else if (mode === "disassemble") output = disassemble(input, true);
    else if (mode === "info") output = info(input);
    else throw new Error(`Unknown LuauCore mode: ${mode}`);
    postMessage({ id, ok: true, output });
  } catch (error) {
    postMessage({ id, ok: false, fatal: lastPanic !== null, error: lastPanic ?? error?.message ?? String(error) });
  }
};
