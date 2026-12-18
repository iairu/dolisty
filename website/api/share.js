// The invitation relay: shared projects for people who have no WebDAV folder
// in common (see Native/src/cloud/invite.rs for the app's side).
//
// It speaks just enough WebDAV for Dolisty's file sync: HEAD, GET and PUT of
// /api/share/<id>/<file>, with ETags, If-Match and If-None-Match: *. The
// file is sealed on the device with the invitation's secret (ChaCha20-
// Poly1305), which never reaches this server: the link's secret stays in the
// "#" part, and the app sends only a token derived from it (SHA-256), as the
// Basic-auth password. The file is stored at a name made from the id and that
// token, so a wrong token finds nothing and nobody can list the files.
//
// Storage: a private Vercel Blob store connected to this project.

import { get, head, put, BlobPreconditionFailedError } from "@vercel/blob";
import { createHash } from "node:crypto";

/** Larger than any shared project's file; a guard against misuse. */
const MAX_BYTES = 2 * 1024 * 1024;
/** Every Dolisty sync file starts with this. */
const MAGIC = "DLCLOUD1";
const ID = /^[A-Za-z0-9_-]{16,64}$/;
const FILE = /^[A-Za-z0-9._-]{1,64}$/;

const CORS = {
  "Access-Control-Allow-Origin": "*",
  "Access-Control-Allow-Methods": "GET, HEAD, PUT, OPTIONS, MKCOL",
  "Access-Control-Allow-Headers": "Authorization, Content-Type, If-Match, If-None-Match",
  "Access-Control-Expose-Headers": "ETag",
  "Access-Control-Max-Age": "86400",
};

function reply(status, body = null, headers = {}) {
  return new Response(body, {
    status,
    headers: {
      ...CORS,
      "Cache-Control": "no-store",
      "X-Content-Type-Options": "nosniff",
      ...headers,
    },
  });
}

/** `"abc"` for an ETag in any spelling (`W/"abc"`, `abc`). */
function quoted(etag) {
  return `"${String(etag || "").replace(/^W\//, "").replace(/"/g, "")}"`;
}

function bare(etag) {
  return String(etag || "").replace(/^W\//, "").replace(/"/g, "").trim();
}

/** The blob's name for a request, or a Response saying why there is none. */
function locate(request) {
  // vercel.json rewrites /api/share/<id>/<file> to ?id=<id>&file=<file>.
  const url = new URL(request.url);
  const id = url.searchParams.get("id") || "";
  const file = url.searchParams.get("file") || "dolisty.share";
  if (!ID.test(id)) return reply(404);
  if (!FILE.test(file)) return reply(404);
  const auth = request.headers.get("authorization") || "";
  const m = auth.match(/^Basic\s+(.+)$/i);
  if (!m) return reply(401, null, { "WWW-Authenticate": 'Basic realm="Dolisty"' });
  let decoded = "";
  try {
    decoded = Buffer.from(m[1], "base64").toString("utf8");
  } catch {
    return reply(401);
  }
  const token = decoded.slice(decoded.indexOf(":") + 1);
  if (token.length < 32) return reply(401);
  const key = createHash("sha256").update(`${id}\n${file}\n${token}`).digest("hex");
  return `shares/${key}`;
}

async function current(name) {
  try {
    return await head(name);
  } catch {
    return null;
  }
}

async function HEAD(request) {
  const name = locate(request);
  if (name instanceof Response) return name;
  const meta = await current(name);
  if (!meta) return reply(404);
  return reply(200, null, { ETag: quoted(meta.etag), "Content-Length": String(meta.size) });
}

async function GET(request) {
  const name = locate(request);
  if (name instanceof Response) return name;
  const result = await get(name, { access: "private", useCache: false }).catch(() => null);
  if (!result || result.statusCode !== 200) return reply(404);
  return reply(200, result.stream, {
    "Content-Type": "application/octet-stream",
    ETag: quoted(result.blob.etag),
  });
}

async function PUT(request) {
  const name = locate(request);
  if (name instanceof Response) return name;
  const length = Number(request.headers.get("content-length") || 0);
  if (length > MAX_BYTES) return reply(413);
  const body = Buffer.from(await request.arrayBuffer());
  if (body.length > MAX_BYTES) return reply(413);
  if (body.length <= 36 || body.subarray(0, 8).toString("latin1") !== MAGIC) return reply(415);
  const ifMatch = bare(request.headers.get("if-match"));
  const create = (request.headers.get("if-none-match") || "").trim() === "*";
  const options = {
    access: "private",
    contentType: "application/octet-stream",
    cacheControlMaxAge: 60,
    addRandomSuffix: false,
  };
  if (ifMatch) options.ifMatch = ifMatch;
  else if (!create) options.allowOverwrite = true;
  try {
    const blob = await put(name, body, options);
    return reply(create ? 201 : 200, null, { ETag: quoted(blob.etag) });
  } catch (err) {
    if (err instanceof BlobPreconditionFailedError) return reply(412);
    // Creating a file that is already there: someone else was first.
    if (create && (await current(name))) return reply(412);
    console.error("share relay put failed", err?.message || err);
    return reply(503);
  }
}

export default {
  async fetch(request) {
    switch (request.method) {
      case "OPTIONS":
        return reply(204);
      case "MKCOL":
        // The folder is always there (the client may ask to make it).
        return reply(201);
      case "HEAD":
        return HEAD(request);
      case "GET":
        return GET(request);
      case "PUT":
        return PUT(request);
      default:
        return reply(405, null, { Allow: "GET, HEAD, PUT, OPTIONS" });
    }
  },
};
