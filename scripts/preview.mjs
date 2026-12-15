import { spawnSync } from "node:child_process";
import { createServer } from "node:http";
import { createReadStream, existsSync, statSync } from "node:fs";
import { resolve, dirname, extname, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
function run(command, args, extraEnv = {}) {
  const result = spawnSync(command, args, { cwd: root, stdio: "inherit", env: { ...process.env, ...extraEnv } });
  if (result.error) throw result.error;
  if (result.status !== 0) throw Error(`${command} exited with ${result.status}`);
}
if (!process.argv.includes("--serve-only")) {
  run("cargo", ["rustc", "--locked", "--lib", "--target", "wasm32-unknown-unknown", "--", "-C", "link-arg=-z", "-C", "link-arg=stack-size=8388608"], { RUSTC_BOOTSTRAP: "wasm_thread" });
  const localBindgen = resolve(root, ".tools/wasm-bindgen/wasm-bindgen");
  const bindgen = process.env.WASM_BINDGEN || (existsSync(localBindgen) ? localBindgen : "wasm-bindgen");
  const version = spawnSync(bindgen, ["--version"], { encoding: "utf8" });
  if (version.stdout?.trim() !== "wasm-bindgen 0.2.130") throw Error("需要 wasm-bindgen-cli 0.2.130，见 README.md");
  run(bindgen, ["--target", "web", "--out-dir", "web/pkg", "target/wasm32-unknown-unknown/debug/victor.wasm"]);
}
if (process.argv.includes("--build-only")) process.exit(0);
const webRoot = resolve(root, "web");
const types = { ".html": "text/html; charset=utf-8", ".js": "text/javascript", ".wasm": "application/wasm", ".css": "text/css" };
const port = Number(process.env.PORT || 4173);
const server = createServer((req, res) => {
  try {
    const pathname = decodeURIComponent(new URL(req.url, "http://localhost").pathname);
    const path = resolve(webRoot, `.${pathname === "/" ? "/index.html" : pathname}`);
    if (!path.startsWith(webRoot + sep) || !existsSync(path) || !statSync(path).isFile()) {
      res.writeHead(404); res.end("Not found"); return;
    }
    res.writeHead(200, {
      "Content-Type": types[extname(path)] || "application/octet-stream",
      "Cross-Origin-Opener-Policy": "same-origin",
      "Cross-Origin-Embedder-Policy": "require-corp",
      "Cache-Control": "no-store",
    });
    createReadStream(path).pipe(res);
  } catch { res.writeHead(400); res.end("Bad request"); }
});
server.listen(port, "127.0.0.1", () => console.log(`Victor GPUI preview: http://127.0.0.1:${port}`));
server.on("error", error => { console.error(error.message); process.exitCode = 1; });
