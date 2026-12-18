// Deletes the invitation relay's files (see share.js) that nobody has
// changed for 12 months, as the trust page promises. Vercel runs it daily
// (vercel.json "crons") and sends "Authorization: Bearer $CRON_SECRET";
// without that secret set in the project, it does nothing.

import { del, list } from "@vercel/blob";

const MAX_AGE_MS = 365 * 24 * 60 * 60 * 1000;

export default {
  async fetch(request) {
    const secret = process.env.CRON_SECRET;
    if (!secret || request.headers.get("authorization") !== `Bearer ${secret}`) {
      return new Response("Unauthorized", { status: 401 });
    }
    const cutoff = Date.now() - MAX_AGE_MS;
    let cursor;
    let deleted = 0;
    do {
      const page = await list({ prefix: "shares/", cursor, limit: 1000 });
      const old = page.blobs.filter((b) => new Date(b.uploadedAt).getTime() < cutoff).map((b) => b.url);
      if (old.length) {
        await del(old);
        deleted += old.length;
      }
      cursor = page.hasMore ? page.cursor : undefined;
    } while (cursor);
    return Response.json({ deleted });
  },
};
