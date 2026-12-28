// #501: Tests of the container of the web version. Need Docker and the image from `make web-image`; start with
// `make web-image-test`. Not part of `npx playwright test`.
const { defineConfig } = require("@playwright/test");

module.exports = defineConfig({
  testDir: ".",
  testMatch: "web-image.container.js",
  timeout: 90_000,
  expect: { timeout: 30_000 },
  workers: 1,
  outputDir: "test-results/web-image",
  reporter: "list",
  use: { baseURL: "http://127.0.0.1:8080", channel: "chrome", locale: "de-CH", viewport: { width: 1600, height: 1000 } },
});
