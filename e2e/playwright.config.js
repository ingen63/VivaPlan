// User interface tests (Playwright). Starts the local development server and uses the installed
// Google Chrome (no browser download). No data is sent to the internet.
const { defineConfig } = require("@playwright/test");

const PORT = process.env.PORT || 8812;
const WEB_PORT = process.env.WEB_PORT || 8813; // #498: web version, built with `make web`
/** A name for this computer that is not localhost: for the browser an address without https (not a secure context). */
const HTTP = { launchOptions: { args: ["--host-resolver-rules=MAP vivaplan.test 127.0.0.1"] } };
const env = { PATH: `${process.env.HOME}/.cargo/bin:${process.env.PATH}` };

module.exports = defineConfig({
  testDir: ".",
  timeout: 90_000,
  expect: { timeout: 30_000 },
  fullyParallel: true,
  workers: process.env.CI ? 2 : 4, // the GitHub runner has 2 cores; with 4 workers the development server lacked computing time (run 43746959803)
  reporter: [["list"], ["json", { outputFile: "results.json" }], ["html", { open: "never" }]],
  use: {
    baseURL: `http://127.0.0.1:${PORT}`,
    channel: "chrome",
    viewport: { width: 1600, height: 1000 }, // #336: navigation, card (900 px) and preview fit next to each other
    locale: "de-CH", // #170/AK7: system language German; the user interface starts in German
    acceptDownloads: true,
    trace: "retain-on-failure",
    screenshot: "only-on-failure",
  },
  projects: [
    { name: "main", testMatch: "*.spec.js", testIgnore: ["ui-cancel.spec.js", "ui-web*.spec.js"] },
    { name: "cancel", testMatch: "ui-cancel.spec.js", dependencies: ["main"], fullyParallel: false, workers: 1 },
    // #498: computes with several workers and measures times, therefore alone; on its own: npx playwright test ui-web --no-deps
    { name: "web", testMatch: "ui-web*.spec.js", dependencies: ["cancel"], fullyParallel: false, workers: 1, use: { baseURL: `http://127.0.0.1:${WEB_PORT}`, ...HTTP } },
    // #502/AK5: the same page without https, as in a home network: no service worker, no access to files
    { name: "web-http", testMatch: "ui-web.spec.js", dependencies: ["web"], fullyParallel: false, workers: 1, use: { baseURL: `http://vivaplan.test:${WEB_PORT}`, ...HTTP } },
  ],
  webServer: [{
    command: `cargo build -q --release -p vivaplan-cli && target/release/vivaplan ui-dev --port ${PORT}`,
    cwd: "..",
    url: `http://127.0.0.1:${PORT}/`,
    reuseExistingServer: true,
    timeout: 300_000,
    env,
  }, {
    command: `tools/build-web.sh && node e2e/static-server.js "\${CARGO_TARGET_DIR:-target}/web" ${WEB_PORT}`,
    cwd: "..",
    url: `http://127.0.0.1:${WEB_PORT}/`,
    reuseExistingServer: true,
    timeout: 600_000,
    env,
  }],
});
