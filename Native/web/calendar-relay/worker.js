// Dolisty calendar relay: lets the Dolisty web app (dolisty.app/app) reach
// calendar servers that do not allow web pages (CORS), such as Google
// Calendar, iCloud and Fastmail. Deploy it to your own Cloudflare account
// (see README.md) and paste its address into the web app's Settings →
// Calendar sync → Relay.
//
// The web app asks for <relay address>/<calendar address>; the relay sends
// the request on unchanged (method, sign-in, body), follows the server's
// redirects itself with the same method and sign-in, and gives the answer
// back with the CORS headers the browser needs. It keeps and logs nothing.
//
// Settings (Workers → your worker → Settings → Variables), both optional:
//   ALLOWED_ORIGINS  pages allowed to use the relay, comma separated
//                    (default: https://dolisty.app)
//   ALLOWED_HOSTS    calendar servers it may reach, comma separated, such as
//                    "caldav.icloud.com,*.icloud.com,www.google.com"
//                    (default: any)

const METHODS = ["GET", "PUT", "DELETE", "PROPFIND", "REPORT", "MKCALENDAR", "MKCOL", "OPTIONS"];
const PASS = ["authorization", "content-type", "depth", "if-match", "if-none-match", "prefer"];

function list(value, fallback) {
  return (value || fallback).split(",").map((s) => s.trim().toLowerCase()).filter(Boolean);
}

function hostAllowed(host, allowed) {
  if (allowed.length === 0) return true;
  return allowed.some((a) => (a.startsWith("*.") ? host.endsWith(a.slice(1)) : host === a));
}

function cors(origin) {
  return {
    "Access-Control-Allow-Origin": origin,
    "Access-Control-Allow-Methods": METHODS.join(", "),
    "Access-Control-Allow-Headers": "Authorization, Content-Type, Depth, If-Match, If-None-Match, Prefer",
    "Access-Control-Expose-Headers": "ETag, Location, DAV",
    "Access-Control-Max-Age": "86400",
    Vary: "Origin",
  };
}

export default {
  async fetch(request, env) {
    const origin = request.headers.get("Origin") || "";
    const origins = list(env.ALLOWED_ORIGINS, "https://dolisty.app");
    if (!origins.includes(origin.toLowerCase())) {
      return new Response("This relay only answers the Dolisty web app.", { status: 403 });
    }
    const headers = cors(origin);
    if (request.method === "OPTIONS" && request.headers.get("Access-Control-Request-Method")) {
      return new Response(null, { status: 204, headers });
    }
    if (!METHODS.includes(request.method)) {
      return new Response("Method not allowed", { status: 405, headers });
    }
    // Everything after the relay's own address is the calendar's address.
    const self = new URL(request.url);
    let target = request.url.slice(self.origin.length + 1);
    if (!/^https?:\/\//i.test(target)) {
      return new Response("Add the calendar's address after the relay's: <relay>/https://…", { status: 400, headers });
    }
    let url = new URL(target);
    const hosts = list(env.ALLOWED_HOSTS, "");
    const out = new Headers();
    for (const name of PASS) {
      const v = request.headers.get(name);
      if (v !== null) out.set(name, v);
    }
    const body = ["GET", "DELETE"].includes(request.method) ? undefined : await request.arrayBuffer();
    let answer;
    // Follow redirects here, keeping the method and the sign-in (iCloud
    // sends each account to a server of its own).
    for (let i = 0; i < 6; i++) {
      if (url.protocol !== "https:" && url.protocol !== "http:") break;
      if (!hostAllowed(url.hostname.toLowerCase(), hosts)) {
        return new Response("This relay does not reach " + url.hostname, { status: 403, headers });
      }
      answer = await fetch(url.toString(), { method: request.method, headers: out, body, redirect: "manual" });
      const to = answer.headers.get("Location");
      if (![301, 302, 303, 307, 308].includes(answer.status) || !to) break;
      url = new URL(to, url);
    }
    const back = new Headers(headers);
    for (const name of ["content-type", "etag", "dav", "location"]) {
      const v = answer.headers.get(name);
      if (v !== null) back.set(name, v);
    }
    return new Response(answer.body, { status: answer.status, headers: back });
  },
};
