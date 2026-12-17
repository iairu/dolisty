# Calendar relay for the Dolisty web app

Calendar sync in the web app is a **work in progress**. Most calendar
servers (Google Calendar, iCloud, Fastmail and many CalDAV servers) do not
let web pages talk to them (CORS), so the browser cannot reach them
directly. The desktop, Android and iPhone apps don't have this problem.

This folder is a tiny relay you run yourself, for free, on Cloudflare
Workers. There is still no Dolisty server: the relay runs in your own
Cloudflare account, passes each request on unchanged and keeps nothing.
Your calendar's app password does pass through it, so only use a relay
you run yourself.

## Set it up (about five minutes)

With the Cloudflare dashboard:

1. Sign in at [dash.cloudflare.com](https://dash.cloudflare.com) (a free
   account is enough) and open **Workers & Pages → Create → Create Worker**.
2. Name it, for example `dolisty-calendar-relay`, and click **Deploy**.
3. Click **Edit code**, replace everything with [`worker.js`](worker.js)
   and click **Deploy** again.
4. Copy the worker's address (`https://dolisty-calendar-relay.<you>.workers.dev/`).
5. In the web app open **Settings → Calendar sync** and paste it into
   **Relay**. Then add a calendar sync as usual.

Or with the command line: `npx wrangler deploy` in this folder.

## Options

Set them under the worker's **Settings → Variables**:

* `ALLOWED_ORIGINS`: the pages allowed to use the relay, comma separated.
  Default `https://dolisty.app`. Add your own address if you host the web
  app yourself.
* `ALLOWED_HOSTS`: the calendar servers it may reach, comma separated, such
  as `www.google.com,apidata.googleusercontent.com,*.icloud.com`. Default:
  any. Setting it keeps others from using your relay for other sites.

## What happens without one

Nothing breaks. A calendar the browser cannot reach shows a notice once,
its sync shows the error in Settings, and every other part of the app works
as usual. Servers that allow the web app's address (CORS), such as a
Nextcloud set up for it, work without a relay.
