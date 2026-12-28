// #498: Web server for the tests of the web version: delivers the files of a folder and nothing else.
// Usage: node static-server.js <folder> <port>
const http = require("http"), fs = require("fs"), path = require("path");

const [root, port] = [path.resolve(process.argv[2]), +process.argv[3]];
const TYPES = { html: "text/html", js: "text/javascript", css: "text/css", svg: "image/svg+xml", md: "text/markdown", json: "application/json", wasm: "application/wasm", png: "image/png" };

http.createServer((req, res) => {
  const url = req.url === "/" ? "/index.html" : decodeURIComponent(req.url);
  const file = path.join(root, url);
  if (req.method !== "GET" || !file.startsWith(root + path.sep) || !fs.statSync(file, { throwIfNoEntry: false })?.isFile()) {
    res.writeHead(req.method === "GET" ? 404 : 405).end();
    return;
  }
  res.writeHead(200, { "content-type": TYPES[path.extname(file).slice(1)] ?? "application/octet-stream", "cache-control": "no-store" });
  fs.createReadStream(file).pipe(res);
}).listen(port, "127.0.0.1", () => console.log(`${root}: http://127.0.0.1:${port}/`));
