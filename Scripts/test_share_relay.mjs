// Runs the invitation relay (share.js) on http://127.0.0.1:8098 with an
// in-memory stand-in for Vercel Blob, for Native/tests/cloud_webdav.rs:
//
//   node Scripts/test_share_relay.mjs &
//   DOLISTY_RELAY_TEST=http://127.0.0.1:8098/api/share cargo test --test cloud_webdav
//
// Needs Node 20+ (module.register); no npm install, @vercel/blob is faked.
import { createServer } from "node:http";
import { register } from "node:module";

const fake = `
const store = new Map();
let n = 0;
export class BlobPreconditionFailedError extends Error {}
export async function head(name) {
  const b = store.get(name);
  if (!b) throw new Error("not found");
  return { etag: b.etag, size: b.body.length };
}
export async function get(name) {
  const b = store.get(name);
  if (!b) return null;
  return { statusCode: 200, stream: new Blob([b.body]).stream(), blob: { etag: b.etag } };
}
export async function put(name, body, o) {
  const b = store.get(name);
  if (o.ifMatch !== undefined && (!b || b.etag !== o.ifMatch)) throw new BlobPreconditionFailedError();
  if (b && !o.ifMatch && !o.allowOverwrite) throw new Error("This blob already exists");
  const etag = "e" + ++n;
  store.set(name, { body: Buffer.from(body), etag });
  return { etag };
}`;
register(
  "data:text/javascript," +
    encodeURIComponent(`
export async function resolve(spec, ctx, next) {
  if (spec === "@vercel/blob") return { url: "data:text/javascript," + encodeURIComponent(${JSON.stringify(fake)}), shortCircuit: true };
  return next(spec, ctx);
}`),
);
const relay = (await import("../website/api/share.js")).default;

const port = Number(process.env.PORT || 8098);
createServer(async (req, res) => {
  // vercel.json's rewrite: /api/share/<id>/<file> -> ?id=<id>&file=<file>
  const url = new URL(req.url, `http://127.0.0.1:${port}`);
  const [id, file] = url.pathname.replace(/^\/api\/share\/?/, "").split("/");
  const target = new URL(`/api/share?id=${id || ""}${file ? `&file=${file}` : ""}`, url);
  const chunks = [];
  for await (const c of req) chunks.push(c);
  const body = ["GET", "HEAD"].includes(req.method) ? undefined : Buffer.concat(chunks);
  const r = await relay.fetch(new Request(target, { method: req.method, headers: req.headers, body }));
  res.writeHead(r.status, Object.fromEntries(r.headers));
  res.end(r.body && req.method !== "HEAD" ? Buffer.from(await r.arrayBuffer()) : undefined);
}).listen(port, "127.0.0.1", () => console.log(`relay on http://127.0.0.1:${port}/api/share`));
