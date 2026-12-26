// Local Luau bytecode and Roblox project-file worker.
import init, {
  decompile,
  disassemble,
  info,
  inspect_project,
  export_project_binary
} from "./pumbaa/pumbaa_luau_web.js";

let lastPanic = null;
globalThis.__pumbaaDecompilerPanic = (message) => { lastPanic = message; };
const ready = init();

self.onmessage = async ({ data: { id, bytes, mode = "decompile", format = "binary" } }) => {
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
    else if (mode === "inspect-project") output = inspect_project(input, format);
    else if (mode === "export-project") output = export_project_binary(input, format);
    else throw new Error(`Unknown LuauCore mode: ${mode}`);

    if (output instanceof Uint8Array) {
      postMessage({ id, ok: true, output }, [output.buffer]);
    } else {
      postMessage({ id, ok: true, output });
    }
  } catch (error) {
    postMessage({ id, ok: false, fatal: lastPanic !== null, error: lastPanic ?? error?.message ?? String(error) });
  }
};
