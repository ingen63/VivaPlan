// #498: One instance of the engine (WebAssembly) in a Web Worker. It answers one message after the other:
// {module} starts it; {id, request, op: "call" | "part" | "merge", index, count, parts} computes, see crates/web/src/lib.rs.
// Answers: {id, answer} (bytes; a part with its first byte, see `part`), during a computation {id, progress: [done,
// total]} (runs) and {id, prepared} (how often return paths were generated, 1.5: half of the second time), {id, crash} after a panic or without memory. After a crash the page discards the worker.
"use strict";
/** Shortest time between two reports of the progress in milliseconds. */
const REPORT_MS = 100;
let engine = null, ready = null, current = null, reported = 0, preparations = 0, panic = "";

const host = {
  now_ms: () => performance.now(),
  epoch_ms: () => Date.now(),
  progress(done, total) {
    const now = performance.now();
    if (now - reported < REPORT_MS) return;
    reported = now;
    postMessage({ id: current, progress: [done, total] });
  },
  preparing(done, total) {
    if (done === total) preparations++;
    const now = performance.now();
    if (now - reported < REPORT_MS) return;
    reported = now;
    postMessage({ id: current, prepared: done === total ? preparations : preparations + done / total });
  },
  log(at, len) { panic = new TextDecoder().decode(new Uint8Array(engine.memory.buffer, at, len)); },
};

/** Copies bytes into the memory of the engine. */
function put(bytes) {
  const at = engine.alloc(bytes.length);
  new Uint8Array(engine.memory.buffer, at, bytes.length).set(bytes);
  return { at, len: bytes.length };
}
/** Copy of the answer at `at`, which is given back. */
function take(at) {
  const len = new DataView(engine.memory.buffer).getUint32(at, true);
  const bytes = new Uint8Array(engine.memory.buffer, at + 4, len).slice();
  engine.release(at, len + 4);
  return bytes;
}
function compute({ op, request, index, count, parts }) {
  const input = put(request);
  if (op === "call") {
    const answer = take(engine.call(input.at, input.len));
    engine.release(input.at, input.len); // this worker goes on answering; the others end with their computation
    return answer;
  }
  if (op === "part") return take(engine.part(input.at, input.len, index, count));
  // Every part is released here as soon as it is copied; the first byte only says that it is a part.
  const blocks = [];
  while (parts.length) blocks.push(put(new Uint8Array(parts.shift(), 1)));
  const table = put(new Uint8Array(new Uint32Array(blocks.flatMap(b => [b.at, b.len])).buffer));
  return take(engine.merge(input.at, input.len, table.at, blocks.length));
}

onmessage = async ({ data }) => {
  try {
    if (data.module) ready = WebAssembly.instantiate(data.module, { host }).then(i => { engine = i.exports; });
    await ready; // a request may arrive before the instance is ready
    if (data.module) return;
    current = data.id; preparations = 0;
    const { buffer } = compute(data);
    postMessage({ id: data.id, answer: buffer }, [buffer]);
  } catch (e) { postMessage({ id: data.id, crash: panic || String(e) }); }
};
