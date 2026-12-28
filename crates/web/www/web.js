// #498: Engine of the web version. Takes the commands of api.js and computes them in Web Workers on the device of the
// user; nothing is sent anywhere. Only the page built by `make web` loads this script (before api.js).
// - Short commands go one after the other to one worker that stays.
// - Long ones (HEAVY) get workers of their own, divided into parts if possible (#497, docs/ENTWICKLUNG.md). They end
//   with the computation: this gives back their memory and makes cancelling immediate.
"use strict";
window.VivaPlanWeb = (() => {
  /** #498/AK6: Paths of a new plan on a small device. Preliminary: not yet measured on real devices (#493/AK2). */
  const SMALL_DEVICE_PATHS = 5000;
  const smallDevice = () => matchMedia("(pointer: coarse)").matches; // operated with the finger: tablet, smartphone
  /** Every worker needs memory of its own, a small device has little of it. */
  const MAX_WORKERS = { small: 4, large: 8 };
  const workerCount = () => Math.max(1, Math.min(navigator.hardwareConcurrency || 2, smallDevice() ? MAX_WORKERS.small : MAX_WORKERS.large));
  /** Parts per worker: cores of different speed end at about the same time. */
  const PARTS_PER_WORKER = 3;
  const MAX_PARTS = 1024; // limit of the engine
  /** Fewer paths are not worth a part of their own. */
  const MIN_PATHS_PER_PART = 50;
  /** With variations a part first generates all its paths without reporting; more paths would leave the progress still. */
  const MAX_PATHS_PER_PART = 500;
  const HEAVY = ["run_simulation", "optimize", "rerun_paths", "bench_plan"];
  /** While merging the progress creeps on: after this time it has covered two thirds of the rest. */
  const MERGE_MS = 10_000;
  /** After this time the page says that the engine is still loading. */
  const LOAD_NOTICE_MS = 4000;

  // ---------- Loading ----------
  let loading = null;
  async function load() {
    const slow = setTimeout(showLoading, LOAD_NOTICE_MS);
    try {
      const r = await fetch("vivaplan.wasm");
      if (!r.ok) throw new Error(`vivaplan.wasm: ${r.status}`);
      return await WebAssembly.compile(await r.arrayBuffer());
    } catch (e) { loading = null; throw e; } // the next command tries again
    finally { clearTimeout(slow); document.getElementById("engineLoading")?.remove(); }
  }
  const engineModule = () => loading ||= load();
  function showLoading() {
    const el = document.createElement("div");
    el.id = "engineLoading"; el.className = "card"; el.setAttribute("role", "status");
    el.style.cssText = "position:fixed;left:16px;right:16px;bottom:16px;z-index:100;margin:0 auto;max-width:600px";
    el.innerHTML = tr("webEngine.loading");
    document.body.append(el);
  }

  // ---------- Workers ----------
  function crashed(detail) {
    console.error(detail);
    return new Error(tr("webEngine.crashed"));
  }
  /** Starts a worker; it answers one message at a time. After a crash it is `dead`. */
  function startWorker(module) {
    const worker = new Worker("worker.js");
    let pending = null, dead = null;
    const end = error => {
      if (dead) return;
      dead = error; worker.terminate();
      pending?.reject(error); pending = null;
    };
    worker.onerror = e => { e.preventDefault(); end(crashed(e.message || "worker.js")); };
    worker.onmessageerror = () => end(crashed("messageerror"));
    worker.onmessage = ({ data }) => {
      if (dead) return;
      if (data.crash !== undefined) return end(crashed(data.crash));
      if (data.progress) return pending?.onProgress?.(...data.progress);
      if (data.prepared) return pending?.onPrepared?.(data.prepared);
      const { resolve } = pending; pending = null;
      resolve(new Uint8Array(data.answer));
    };
    worker.postMessage({ module });
    return {
      get dead() { return !!dead; },
      ask: (message, { onProgress, onPrepared, transfer = [] } = {}) => new Promise((resolve, reject) => {
        if (dead) return reject(dead);
        pending = { resolve, reject, onProgress, onPrepared };
        try { worker.postMessage(message, transfer); } catch (e) { end(crashed(e.message)); }
      }),
      stop: () => end(new Error("stopped")),
    };
  }
  /** Result of an answer `{"ok"}` or `{"error"}`; an error is thrown as the message of the engine. */
  function result(bytes) {
    const answer = JSON.parse(new TextDecoder().decode(bytes));
    if (answer.error) throw answer.error;
    return answer.ok;
  }

  /**
   * The request as the engine reads it. #503: with the own series it needs (`series`: reference → text), otherwise those of
   * the plan (series.js).
   */
  async function encoded(cmd, args, series) {
    const own = series ?? await VivaPlanWeb.series?.forRequest(cmd, args);
    return new TextEncoder().encode(JSON.stringify({ cmd, args, ...(own && { series: own }) }));
  }

  // ---------- Short commands ----------
  let steady = null, queue = Promise.resolve();
  async function short(cmd, args, series) {
    const request = await encoded(cmd, args, series), answer = queue.then(async () => {
      const module = await engineModule();
      if (!steady || steady.dead) steady = startWorker(module);
      return result(await steady.ask({ op: "call", request }));
    });
    queue = answer.catch(() => {});
    return answer;
  }

  // ---------- Long computations ----------
  /** Running computations by `jobId`. */
  const jobs = new Map();
  /** Number of parts of a computation; 1: undivided. */
  function partCount(cmd, args) {
    const workers = workerCount();
    if (cmd === "rerun_paths") return Math.max(1, Math.min(workers, args.picks.length));
    // One part per search, and one for the plan as it is
    if (cmd === "optimize") return args.request.strategies.length * (args.request.property === "both" ? 2 : 1) + 1;
    const returns = args.plan?.returns, source = returns?.source;
    if (cmd !== "run_simulation" || !["rolling", "bootstrap", "parametric"].includes(source)) return 1;
    const paths = returns[source]?.paths ?? Infinity; // rolling: known only to the engine
    if (!Number.isFinite(paths)) return workers * PARTS_PER_WORKER;
    const parts = Math.max(workers * PARTS_PER_WORKER, Math.ceil(paths / MAX_PATHS_PER_PART));
    return Math.max(1, Math.min(parts, MAX_PARTS, Math.floor(paths / MIN_PATHS_PER_PART)));
  }
  const sum = list => list.reduce((a, b) => a + b, 0);
  /**
   * Share of the work done; it never goes back. The total of an optimization is an estimate: close to it the share only
   * creeps on. Generating return paths does not count as runs, but moves it too: every time half of what is left of 5 %.
   */
  function share(job) {
    const x = job.total > 0 ? sum(job.done) / job.total : 0, runs = x < 0.9 ? x : 1 - 0.1 * Math.exp((0.9 - x) / 0.1);
    const prepared = 1 - 2 ** (-sum(job.prepared) / job.prepared.length);
    let shown = 0.95 * runs + 0.05 * prepared;
    if (job.merging) shown = 1 - (1 - shown) * Math.exp((job.merging - performance.now()) / MERGE_MS); // reports nothing
    return job.shown = Math.max(job.shown, shown);
  }
  async function divided(job, workers, request, count, wholeTotal) {
    const parts = [];
    let next = 0;
    job.done = Array(count).fill(0); job.prepared = Array(count).fill(0); // the parts report in any order
    await Promise.all(workers.map(async w => {
      while (next < count) {
        const index = next++;
        let own = 0;
        // In an optimization every part reports the total of all of them.
        const bytes = await w.ask({ op: "part", request, index, count }, {
          onProgress: (done, total) => { own = total; job.done[index] = done; job.total = wholeTotal ? total : total * count; },
          onPrepared: n => { job.prepared[index] = n; },
        });
        if (bytes[0] !== 1) result(bytes.subarray(1));
        if (!wholeTotal && own) job.done[index] = own;
        parts.push(bytes.buffer);
      }
    }));
    job.merging = performance.now();
    workers.slice(1).forEach(w => w.stop()); // gives back their memory before merging
    return workers[0].ask({ op: "merge", request, parts }, { transfer: parts });
  }
  async function long(cmd, args) {
    const job = { done: [0], prepared: [0], total: 0, shown: 0, cancelled: false }, workers = [], t0 = performance.now();
    const stopped = new Promise((_, reject) => {
      job.cancel = () => { job.cancelled = true; reject({ code: "cancelled", params: {}, text: "Cancelled" }); };
    });
    stopped.catch(() => {}); // also if it is cancelled at the very end
    if (args.jobId != null) jobs.set(args.jobId, job);
    const compute = async () => {
      const request = await encoded(cmd, args), module = await engineModule(), count = partCount(cmd, args);
      if (job.cancelled) return null;
      for (let i = Math.min(workerCount(), count); i > 0; i--) workers.push(startWorker(module));
      if (count > 1) return divided(job, workers, request, count, cmd === "optimize");
      return workers[0].ask({ op: "call", request }, {
        onProgress: (done, total) => { job.done[0] = done; job.total = total; }, onPrepared: n => { job.prepared[0] = n; },
      });
    };
    try {
      const out = result(await Promise.race([compute(), stopped]));
      if ("elapsedMs" in out) out.elapsedMs = performance.now() - t0; // the engine knows only its last step
      return out;
    } catch (e) {
      // Like the engine: a cancelled simulation is an answer with this error
      if (job.cancelled && cmd === "run_simulation") return { issues: [], error: e, single: null, batch: null, scenarios: null, elapsedMs: 0 };
      throw e;
    } finally {
      workers.forEach(w => w.stop());
      jobs.delete(args.jobId);
    }
  }
  function progress(id) {
    const job = jobs.get(id), total = 1e6;
    return { id, active: !!job, cancelled: !!job?.cancelled, done: job ? Math.round(share(job) * total) : 0, total: job ? total : 0 };
  }

  async function call(cmd, args, series) {
    if (cmd === "progress_get") return progress(args.jobId);
    if (cmd === "cancel_job") { jobs.get(args.jobId)?.cancel(); return null; }
    if (!HEAVY.includes(cmd)) {
      const out = await short(cmd, args, series);
      if (["example_plan", "blank_plan"].includes(cmd) && smallDevice())
        for (const source of ["bootstrap", "parametric"]) if (out.returns?.[source]) out.returns[source].paths = SMALL_DEVICE_PATHS;
      return out;
    }
    const out = await long(cmd, args);
    if (cmd === "bench_plan") { // measured with one worker, a simulation uses all
      const n = workerCount();
      out.usPerRun /= n; out.usGenerate /= n; out.cores = n;
    }
    return out;
  }
  engineModule().catch(() => {}); // while the texts load; the first command reports an error
  return {
    call,
    /** How much longer an optimization of `searches` takes than with all workers busy: one search uses one worker. */
    searchFactor: searches => { const n = workerCount(); return n / Math.min(n, Math.max(1, searches)); },
  };
})();
