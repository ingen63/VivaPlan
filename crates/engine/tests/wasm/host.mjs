// #496: Runs the WebAssembly module of the engine in Node, in place of the page in the browser.
//
// Usage: node host.mjs <module.wasm>, on stdin {"clock": {"epochMs", "stepMs"} | null, "requests": [{"cmd", "args"}]}.
// With `clock` the time stands still at `epochMs` and `now_ms` advances by `stepMs` per call; otherwise the real clock.
// Writes one line of JSON for the imports of the module and one per request: the answer of the module, or
// {"crash": <text>} if it panicked. All requests go to the same instance, like in a page.
import { readFileSync, writeSync } from "node:fs";

const { clock, requests } = JSON.parse(readFileSync(0, "utf8"));
const module = await WebAssembly.compile(readFileSync(process.argv[2]));
let ticks = 0;
let panic = "";
const text = (at, len) => new TextDecoder().decode(new Uint8Array(engine.memory.buffer, at, len));
const host = {
  now_ms: () => (clock ? clock.stepMs * ticks++ : performance.now()),
  epoch_ms: () => (clock ? clock.epochMs : Date.now()),
  log: (at, len) => { panic = text(at, len); },
};
const engine = (await WebAssembly.instantiate(module, { host })).exports;

function ask(request) {
  const bytes = new TextEncoder().encode(JSON.stringify(request));
  const input = engine.alloc(bytes.length);
  new Uint8Array(engine.memory.buffer, input, bytes.length).set(bytes);
  const output = engine.call(input, bytes.length);
  const len = new DataView(engine.memory.buffer).getUint32(output, true);
  const answer = text(output + 4, len);
  engine.release(input, bytes.length);
  engine.release(output, len + 4);
  return answer;
}

function print(line) {
  const bytes = Buffer.from(line + "\n");
  for (let at = 0; at < bytes.length;) {
    try { at += writeSync(1, bytes, at); } catch (e) { if (e.code !== "EAGAIN") throw e; }
  }
}

print(JSON.stringify(WebAssembly.Module.imports(module).map(i => `${i.module}.${i.name}`)));
for (const request of requests) {
  try { print(ask(request)); } catch (e) { print(JSON.stringify({ crash: `${e}: ${panic}` })); }
}
