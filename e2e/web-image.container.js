// #501: The container of the web version, started with the compose.yaml of the release. The tests build on each other:
// start, security settings, answers, browser, update. Tests with @browser need Google Chrome.
const { test, expect } = require("@playwright/test");
const { execFileSync, spawnSync } = require("child_process");
const fs = require("fs"), os = require("os"), path = require("path");
const { open, noErrors } = require("./helpers");
const { prepare, setPlan, simulate, done } = require("./web");

const CONTAINER = path.join(__dirname, "../crates/web/container");
const COMPOSE = fs.readFileSync(path.join(CONTAINER, "compose.yaml"), "utf8");
const IMAGE = COMPOSE.match(/^\s*image:\s*(\S+)/m)[1], NEXT = "vivaplan-web-test:next";
const PROJECT = "vivaplan-test";

const docker = (...args) => execFileSync("docker", args, { encoding: "utf8" }).trim();
let folder;
/** Writes the compose.yaml with this image to an empty folder and starts it like a user. */
function up(image) {
  fs.writeFileSync(path.join(folder, "compose.yaml"), COMPOSE.replace(IMAGE, image));
  execFileSync("docker", ["compose", "-p", PROJECT, "up", "-d"], { cwd: folder, stdio: "pipe" });
  return docker("compose", "-p", PROJECT, "ps", "-q");
}
const container = () => docker("compose", "-p", PROJECT, "ps", "-q");
const health = () => docker("inspect", container(), "--format", "{{.State.Health.Status}}");
const inside = (...command) => docker("exec", container(), ...command);

test.describe.configure({ mode: "serial" });
test.describe("Container of the web version (#501)", () => {
  test.beforeAll(() => { folder = fs.mkdtempSync(path.join(os.tmpdir(), "vivaplan-web-")); });
  test.afterAll(() => {
    spawnSync("docker", ["compose", "-p", PROJECT, "down"], { cwd: folder });
    spawnSync("docker", ["image", "rm", NEXT]);
    fs.rmSync(folder, { recursive: true });
  });

  test("AK1: docker compose up -d starts the page, healthy within 30 seconds", async ({ request }) => {
    const start = Date.now();
    up(IMAGE);
    await expect.poll(health, { timeout: 30_000 - (Date.now() - start), intervals: [500] }).toBe("healthy");
    console.log(`healthy after ${((Date.now() - start) / 1000).toFixed(1)} s`);
    expect((await request.get("/")).status()).toBe(200);
  });

  test("AK2: without root, read-only, without privileges and without volume", () => {
    const [info] = JSON.parse(docker("inspect", container()));
    expect(info.HostConfig).toMatchObject({ ReadonlyRootfs: true, Privileged: false, CapDrop: ["ALL"], CapAdd: null, Binds: null });
    expect(info.HostConfig.SecurityOpt).toEqual(["no-new-privileges:true"]);
    expect(info.Mounts.filter(m => m.Type !== "tmpfs")).toEqual([]);
    expect(info.Config.Volumes ?? {}).toEqual({});
    // effective, for the running nginx
    const status = inside("cat", "/proc/1/status");
    expect(status).toMatch(/^Name:\s+nginx$/m);
    expect(status).toMatch(/^Uid:\s+101\s+101\s+101\s+101$/m);
    expect(status).toMatch(/^CapPrm:\s+0+$/m);
    expect(status).toMatch(/^CapEff:\s+0+$/m);
    expect(status).toMatch(/^CapBnd:\s+0+$/m);
    expect(status).toMatch(/^NoNewPrivs:\s+1$/m);
    for (const file of ["/x", "/srv/vivaplan/x", "/etc/nginx/x"])
      expect(spawnSync("docker", ["exec", "-u", "0", container(), "touch", file], { encoding: "utf8" }).stderr).toContain("Read-only file system");
    // only this computer
    expect(info.HostConfig.PortBindings).toEqual({ "8080/tcp": [{ HostIp: "127.0.0.1", HostPort: "8080" }] });
  });

  test("AK3: security headers, types and caching for every answer; no log of the requests", async ({ request }) => {
    const types = { "/": "text/html", "/vivaplan.wasm": "application/wasm", "/worker.js": "application/javascript", "/small.css": "text/css",
      "/i18n/de.json": "application/json", "/sw.js": "application/javascript", "/manifest.json": "application/json", "/apple-touch-icon.png": "image/png", "/favicon.svg": "image/svg+xml", "/missing": "text/html", "/hilfe/": "text/html" };
    for (const [url, type] of Object.entries(types)) {
      const r = await request.get(url), h = r.headers();
      expect(r.status(), url).toBe({ "/missing": 404, "/hilfe/": 403 }[url] ?? 200);
      expect(h["content-type"], url).toBe(type);
      expect(h["x-content-type-options"], url).toBe("nosniff");
      expect(h["referrer-policy"], url).toBe("no-referrer");
      expect(h["cache-control"], url).toBe("no-cache");
      expect(h["server"], url).toBe("nginx");
      const csp = h["content-security-policy"];
      expect(csp, url).toContain("default-src 'none'");
      // only own sources
      expect(csp.split(/;\s*/).flatMap(d => d.split(" ").slice(1)).filter(s => !["'none'", "'self'", "'wasm-unsafe-eval'", "'unsafe-inline'", "data:"].includes(s))).toEqual([]);
    }
    const first = await request.get("/vivaplan.wasm"), etag = first.headers().etag;
    expect((await first.body()).length).toBeGreaterThan(1_000_000);
    const again = await request.get("/vivaplan.wasm", { headers: { "If-None-Match": etag } });
    expect(again.status()).toBe(304);
    expect(again.headers()["cache-control"]).toBe("no-cache");
    expect((await request.post("/", { data: "x" })).status()).toBe(405);
    expect(docker("logs", container())).toBe("");
    expect(spawnSync("docker", ["logs", container()], { encoding: "utf8" }).stderr).toBe("");
  });

  test("AK3: the page computes with these headers, after an update the browser gets the new version @browser", async ({ page }) => {
    await prepare(page);
    await page.addInitScript(() => {
      window.refused = [];
      document.addEventListener("securitypolicyviolation", e => window.refused.push(`${e.effectiveDirective} ${e.blockedURI}`));
    });
    const errors = await open(page);
    await setPlan(page, { "returns.source": "bootstrap", "returns.bootstrap.paths": 1000 });
    await simulate(page); await done(page);
    expect(await page.evaluate(() => window.refused)).toEqual([]);
    await noErrors(page, errors);

    // #502: with the headers of the container the page gets ready for use without a network
    const offline = p => p.evaluate(async () => (await caches.keys()).length === 2 && !!navigator.serviceWorker.controller);
    await expect.poll(() => offline(page)).toBe(true);

    // Update: the same page with changed scripts, as next version of the image (sealed again like in tools/build-web.sh)
    const build = fs.mkdtempSync(path.join(folder, "next-")), web = path.join(build, "web");
    docker("cp", `${container()}:/srv/vivaplan`, web);
    const edit = (file, change) => fs.writeFileSync(path.join(web, file), change(fs.readFileSync(path.join(web, file), "utf8")));
    for (const file of ["web.js", "worker.js"]) edit(file, t => `${t}\nself.UPDATED = "${file}";\n`);
    edit("index.html", t => t.replace(/(name="vivaplan-build" content=")\w+/, "$1"));
    edit("sw.js", t => t.replace(/const BUILD = \{[\s\S]*?\n\};/, 'const BUILD = { version: "", files: {} };'));
    execFileSync("python3", [path.join(__dirname, "../tools/web_offline.py"), web]);
    fs.writeFileSync(path.join(build, "Dockerfile"), `FROM ${IMAGE}\nCOPY web/ /srv/vivaplan/\n`);
    docker("build", "-q", "-t", NEXT, build);
    expect(await page.evaluate(() => window.UPDATED)).toBeUndefined();
    up(NEXT);
    await expect.poll(health, { intervals: [500] }).toBe("healthy");
    await page.goto("about:blank");
    await page.goto("/"); // no forced reload: the browser uses its cache if it may
    await page.waitForSelector("html[data-ready='1']");
    // #502/AK3: the new version is offered and loaded on click
    await expect(page.locator("#updateNote")).toBeVisible();
    expect(await page.evaluate(() => window.UPDATED)).toBeUndefined();
    const loaded = page.waitForEvent("load");
    await page.locator("#updateNote button").click();
    await loaded;
    await page.waitForSelector("html[data-ready='1']");
    expect(await page.evaluate(() => window.UPDATED)).toBe("web.js");
    expect(await page.evaluate(() => fetch("worker.js").then(r => r.text()))).toContain("UPDATED");
  });
});
