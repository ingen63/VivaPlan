// #496: Runs the WebAssembly module of the engine in Node, in place of the page in the browser.
//
// Usage: node host.mjs <module.wasm>, on stdin {"clock": {"epochMs", "stepMs"} | null, "requests": [{"cmd", "args"}]}.
// With `clock` the time stands still at `epochMs` and `now_ms` advances by `stepMs` per call; otherwise the real clock.
// Writes one line of JSON for the imports of the module and one per request: the answer of the module, or
// {"crash": <text>} if it panicked. All requests go to the same instance, like in a page. #497: A request with
// `"parts": n` is computed in n parts, each in an instance of its own like in n workers, and merged in the first one.
// #498: A request with `"progress": true` is answered with {"steps", "prepared"} instead of its result, each
// a list of [done, total].
import { readFileSync, writeSync } from "node:fs";

const { clock, requests } = JSON.parse(readFileSync(0, "utf8"));
const module = await WebAssembly.compile(readFileSync(process.argv[2]));
let ticks = 0;
let panic = "";
let steps = [], prepared = []; // #498: progress and preparation reported during the current request
const text = (e, at, len) => new TextDecoder().decode(new Uint8Array(e.memory.buffer, at, len));
const host = {
  now_ms: () => (clock ? clock.stepMs * ticks++ : performance.now()),
  epoch_ms: () => (clock ? clock.epochMs : Date.now()),
  progress: (done, total) => { steps.push([done, total]); },
  preparing: (done, total) => { prepared.push([done, total]); },
};
async function start() {
  const log = (at, len) => { panic = text(e, at, len); };
  const e = (await WebAssembly.instantiate(module, { host: { ...host, log } })).exports;
  return e;
}
const engine = await start();
const workers = [];

// Copies bytes into the memory of the instance `e`; later calls may move the memory, not the copy.
function put(e, bytes) {
  const at = e.alloc(bytes.length);
  new Uint8Array(e.memory.buffer, at, bytes.length).set(bytes);
  return { at, len: bytes.length };
}

// Copy of the answer at `at`, which is given back.
function take(e, at) {
  const len = new DataView(e.memory.buffer).getUint32(at, true);
  const bytes = new Uint8Array(e.memory.buffer, at + 4, len).slice();
  e.release(at, len + 4);
  return bytes;
}

async function ask({ parts, progress, ...request }) {
  steps = []; prepared = [];
  const bytes = new TextEncoder().encode(JSON.stringify(request));
  const input = put(engine, bytes);
  const output = parts ? await divided(bytes, input, parts) : engine.call(input.at, input.len);
  const answer = new TextDecoder().decode(take(engine, output));
  engine.release(input.at, input.len);
  return progress ? JSON.stringify({ steps, prepared }) : answer;
}

async function divided(bytes, input, count) {
  const blocks = [];
  for (let i = 0; i < count; i++) {
    const worker = workers[i] ??= await start();
    const request = put(worker, bytes);
    const part = take(worker, worker.part(request.at, request.len, i, count));
    worker.release(request.at, request.len);
    if (part[0] !== 1) throw new Error(new TextDecoder().decode(part.subarray(1)));
    blocks.push(put(engine, part.subarray(1)));
  }
  const table = put(engine, new Uint8Array(new Uint32Array(blocks.flatMap(b => [b.at, b.len])).buffer));
  const output = engine.merge(input.at, input.len, table.at, count);
  for (const b of [...blocks, table]) engine.release(b.at, b.len);
  return output;
}

function print(line) {
  const bytes = Buffer.from(line + "\n");
  for (let at = 0; at < bytes.length;) {
    try { at += writeSync(1, bytes, at); } catch (e) { if (e.code !== "EAGAIN") throw e; }
  }
}

print(JSON.stringify(WebAssembly.Module.imports(module).map(i => `${i.module}.${i.name}`)));
for (const request of requests) {
  try { print(await ask(request)); } catch (e) { print(JSON.stringify({ crash: `${e}: ${panic}` })); }
}
