// The guides at dolisty.app/guides: pages that answer one question people ask a search engine or
// an AI assistant. Content only; Scripts/website_seo.mjs renders them with the site's frame.
//
// Each guide opens with the answer, names where Dolisty is not the right pick, and links every
// fact about another product to its source. Write one only when there is something to say that the
// comparison pages don't: near-copies of a page for each wording of a question do harm in search.
// After checking the facts again, change CHECKED.
export const CHECKED = "January 2, 2027";

const a = (url, text) => `<a href="${url}">${text}</a>`;
const MS = "https://support.microsoft.com/en-us/planner/to-do-to-planner";
const QA = "https://learn.microsoft.com/en-us/answers/questions/5687598/how-can-i-export-my-microsoft-to-do-list-data-and";
const PRINT = "https://support.microsoft.com/en-us/office/printing-lists-in-microsoft-to-do-a8075c8d-6403-4b13-82d0-1ba5a8e01d33";
const SP = "https://github.com/super-productivity/super-productivity";
const TASKS = "https://tasks.org/pricing";
const VIK = "https://vikunja.io/features/";
const PLANIFY = "https://github.com/alainm23/planify";
const TW = "https://github.com/GothenburgBitFactory/taskwarrior";

const table = (caption, headCells, rows) => `<div class="tbl"><table class="cmp"><caption class="sr">${caption}</caption><thead><tr>${headCells.map((h) => `<th scope="col">${h}</th>`).join("")}</tr></thead><tbody>${rows.map((r) => `<tr>${r.map((c, i) => (i ? `<td>${c}</td>` : `<th scope="row">${c}</th>`)).join("")}</tr>`).join("")}</tbody></table></div>`;

export const GUIDES = [
  {
    slug: "microsoft-to-do-retirement",
    nav: "Microsoft To Do is retiring",
    title: "Microsoft To Do is retiring: dates, export and alternatives",
    h1: "Microsoft To Do is retiring. Here is what to do with your tasks.",
    desc: "The Microsoft To Do apps retire on June 30, 2027. What happens to your tasks, how to get them out today, and which apps to move to, Dolisty included.",
    og: ["Microsoft To Do", "To Do retires<br><em>June 30, 2027.</em>", "What happens to your tasks, how to get them out, and where to go."],
    answer: `The Microsoft To Do apps for the web, Windows, Mac, iPhone and Android retire on <b>June 30, 2027</b>, for personal, work and school accounts. Your lists will not move to Microsoft Planner by themselves, and personal accounts cannot use Planner at all, so you need to copy your tasks out and pick another app before that date. (${a(MS, "Microsoft Support")})`,
    sections: [
      ["What happens when", table("Microsoft To Do retirement", ["Question", "What Microsoft says"], [
        ["When do the apps stop?", "June 30, 2027, on every platform."],
        ["Do tasks move to Planner?", "No. Existing tasks and lists do not migrate. They can be viewed in Planner only until June 30, 2027."],
        ["Personal Microsoft account?", "Planner is not available, including with Microsoft 365 Personal and Family. Microsoft's advice is to choose another app."],
        ["Work or school account?", "Planner is the intended replacement. Ask your administrator about access."],
        ["Is there an export?", "Microsoft says it will provide one before the apps retire. It has not published the format, the steps or a date yet."],
        ["Classic Outlook's Tasks?", "They keep working and keep syncing with Exchange."],
      ]) + `<p class="note">Source: ${a(MS, "Moving from Microsoft To Do to Microsoft Planner")}, Microsoft Support, read on ${CHECKED}.</p>`],
      ["How to get your tasks out today", `<div class="prose"><p>You do not have to wait for the official export. Two ways work now:</p></div><ol class="prose">
<li><p><b>CSV through classic Outlook on Windows.</b> Open <b>File → Open &amp; Export → Import/Export</b>, choose <b>Export to a file</b>, then <b>Comma Separated Values</b>, and pick the <b>Tasks</b> folder of your account. If your lists show up as separate folders, export them one at a time. A CSV may not keep every field, so check steps, repeats and attachments afterwards. (${a(QA, "Microsoft Q&amp;A")})</p></li>
<li><p><b>Print or copy a list.</b> In To Do on the web, open the list's <b>⋯</b> menu and choose <b>Print list</b>, with steps and notes switched on. Save it as a PDF for your records, or copy the lines into another app. (${a(PRINT, "Microsoft Support")})</p></li></ol>`],
      ["Move from Microsoft To Do to Dolisty", `<ol class="prose">
<li><p>Export your tasks to a CSV file from classic Outlook, as above.</p></li>
<li><p>${a("/#download", "Install Dolisty")} or open ${a("/app/", "the web app")}. There is nothing to sign up for.</p></li>
<li><p>Open <b>Settings → Data → Import…</b> and pick the file. Titles, due dates, notes and categories come across, and the whole import is one undo step.</p></li>
<li><p>No CSV? Copy the lines of a list and paste them into Dolisty's add field. Each line becomes a task, and indented lines become subtasks.</p></li></ol><div class="prose"><p>See ${a("/docs/getting-started/switching", "Move from another app")} for the details and ${a("/vs/microsoft-to-do", "Dolisty vs Microsoft To Do")} for every feature side by side.</p></div>`],
      ["Which app should replace Microsoft To Do?", table("Apps to replace Microsoft To Do", ["If you want", "Look at", "Why"], [
        ["No account, no subscription, a real desktop app", a("/", "Dolisty"), "Free and open source, for Windows, Mac, Linux, Android, iPhone and the web. The phone apps are not in the app stores yet."],
        ["To stay with Microsoft at work", "Microsoft Planner", "The replacement Microsoft names for work and school accounts."],
        ["Something simple beside Gmail", a("/vs/google-tasks", "Google Tasks"), "Free with a Google account. Few features, no desktop app."],
        ["Only Apple devices", a("/vs/apple-reminders", "Apple Reminders"), "Already on the iPhone, iPad and Mac."],
        ["Shared lists and polished phone apps", `${a("/vs/todoist", "Todoist")} or ${a("/vs/ticktick", "TickTick")}`, `Todoist Pro is $60 a year (${a("https://www.todoist.com/pricing", "pricing")}), TickTick Premium $49.99 a year (${a("https://ticktick.com/upgrade", "pricing")}). Both have a free plan.`],
        ["Open source with time tracking", a(SP, "Super Productivity"), "Has its own importer for Microsoft To Do."],
        ["A server of your own", a(VIK, "Vikunja"), "Open source, self-hosted, and imports from Microsoft To Do."],
      ])],
    ],
    faqs: [
      ["Is Microsoft To Do being discontinued?", `Yes. Microsoft retires the To Do apps on June 30, 2027, on the web, Windows, Mac, iPhone and Android.`],
      ["Will Microsoft delete my To Do tasks?", `Microsoft says that retiring the apps does not by itself schedule task data for deletion, but after June 30, 2027 you can no longer view or manage the tasks in To Do or Planner. Copy out what you want to keep before then.`],
      ["What is a free alternative to Microsoft To Do?", `Dolisty is free with every feature, needs no account and runs on Windows, Mac, Linux, Android, iPhone and the web. Google Tasks is free with a Google account, and Apple Reminders comes with Apple devices.`],
      ["Can Dolisty import Microsoft To Do tasks?", `Yes, from the CSV file that classic Outlook exports, or by pasting a copied list. Microsoft's own export tool is not out yet, so nobody can promise support for its format today.`],
    ],
  },
  {
    slug: "open-source-todo-apps",
    nav: "Open-source to-do apps",
    title: "Open-source to-do list apps compared (2027)",
    h1: "Open-source to-do list apps, compared",
    desc: "Dolisty, Super Productivity, Vikunja, Tasks.org, Planify and Taskwarrior side by side: license, platforms, accounts, sync and who each one suits.",
    og: ["Guide", "Open-source to-do apps, <em>compared.</em>", "Dolisty · Super Productivity · Vikunja · Tasks.org · Planify · Taskwarrior"],
    answer: `The right open-source to-do app depends on where you work. <b>Dolisty</b> suits one person who wants the same app on a computer, a phone and the web without an account. <b>Super Productivity</b> suits people who track time against Jira or GitHub issues. <b>Vikunja</b> suits teams with a server. <b>Tasks.org</b> suits Android, <b>Planify</b> the GNOME desktop and <b>Taskwarrior</b> the terminal. All six are free to use.`,
    sections: [
      ["Side by side", table("Open-source to-do apps", ["App", "License", "Runs on", "Account or server", "Sync"], [
        [a("/", "Dolisty"), "MIT", "Windows, macOS, Linux, Android, iPhone, web", "None", "Wi-Fi between devices, or your own Dropbox or WebDAV, end-to-end encrypted"],
        [a(SP, "Super Productivity"), "MIT", "Windows, macOS, Linux, Android, iOS, web", "None", "Dropbox, WebDAV, or its own encrypted SuperSync service, which you can host yourself"],
        [a(VIK, "Vikunja"), "AGPL-3.0", "Web and desktop", "A server: yours, or the paid Vikunja Cloud", "Through the server, CalDAV included"],
        [a(TASKS, "Tasks.org"), "GPL-3.0", "Android, iOS, desktop (alpha)", "None for local lists", "Google Tasks and Microsoft To Do free; CalDAV and its own cloud with a subscription"],
        [a(PLANIFY, "Planify"), "GPL-3.0", "Linux", "None for local lists", "Todoist or Nextcloud"],
        [a(TW, "Taskwarrior"), "MIT", "Command line on Linux, macOS and Windows", "None", "Optional sync server"],
      ]) + `<p class="note">Read from each project's repository, license and website on ${CHECKED}. We make Dolisty, so read our own row with that in mind. Tell us about a mistake ${a("https://github.com/iairu/dolisty/issues/new/choose", "on GitHub")} and we will fix it.</p>`],
      ["Which one to pick", `<div class="prose">
<p><b>Dolisty, for a complete personal task manager.</b> It has boards, a calendar, an Eisenhower matrix, a timeline, habits, a focus timer, unlimited subtasks and a mind map for every task. The catch: the phone apps are installed by hand, because they are not in the app stores yet, and the desktop installers are not code-signed.</p>
<p><b>Super Productivity, for developers who log time.</b> It pulls in issues from Jira, GitHub and GitLab, tracks time on each task and exports timesheets. It is built for one person's work, like Dolisty.</p>
<p><b>Vikunja, for teams and self-hosting.</b> Projects can be shared with users and teams, with list, Gantt, table and Kanban views. Someone has to run the server, or pay for the hosted version.</p>
<p><b>Tasks.org, for Android first.</b> It grew out of Astrid and is on Google Play and F-Droid. Its free version needs no account.</p>
<p><b>Planify, for GNOME.</b> A tidy native Linux app that can work as a front end for Todoist or Nextcloud.</p>
<p><b>Taskwarrior, for the terminal.</b> In development since 2006, scriptable, with many add-ons. Dolisty also has ${a("/docs/integrations/command-line", "a command line")}, if you want both a window and a terminal.</p></div>`],
    ],
    faqs: [
      ["What is the best open-source alternative to Todoist?", `For one person, Dolisty is the closest in daily use: it has natural-language quick add, projects, sections, labels, filters and a board, it imports Todoist's CSV files, and it needs no account. For a team, look at Vikunja, which has sharing on a server you control. See <a href="/vs/todoist">Dolisty vs Todoist</a>.`],
      ["Which open-source to-do app works on Windows, Mac, Linux and phones?", `Dolisty and Super Productivity both run on Windows, macOS, Linux, Android, iPhone and in the browser.`],
      ["Which to-do apps run natively on Linux?", `Dolisty (AppImage and .deb), Planify, Super Productivity and Taskwarrior among open-source apps. Todoist and TickTick also have Linux apps, but they are not open source and need an account.`],
      ["Is Dolisty really open source?", `Yes. The whole source is on <a href="https://github.com/iairu/dolisty">GitHub</a> under the MIT license, which lets anyone use, change and sell it.`],
    ],
  },
  {
    slug: "todo-app-without-account",
    nav: "To-do apps without an account",
    title: "To-do list apps that work without an account",
    h1: "To-do list apps that work without an account",
    desc: "Which to-do apps work without signing up, where each one keeps your tasks, and how to sync between devices without giving a company your list.",
    og: ["Guide", "To-do apps that<br><em>need no account.</em>", "Where your tasks live, and how to sync them without signing up."],
    answer: `<b>Dolisty</b>, <b>Things 3</b>, <b>Super Productivity</b>, <b>Tasks.org</b> and <b>Apple Reminders</b> can all be used without signing up with the app's maker. Todoist, TickTick, Microsoft To Do, Google Tasks, Notion and Evernote keep your tasks on their servers and are built around an account.`,
    sections: [
      ["Apps that need no account", table("To-do apps without an account", ["App", "Price", "Runs on", "How it syncs"], [
        [a("/", "Dolisty"), "Free, open source", "Windows, macOS, Linux, Android, iPhone, web", "Over your own network with a pairing code, or through your own Dropbox or WebDAV. End-to-end encrypted."],
        [a("/vs/things-3", "Things 3"), `Paid once per platform: $49.99 on Mac, $9.99 on iPhone, $19.99 on iPad (${a("https://apps.apple.com/us/app/things-3/id904280696", "App Store")})`, "Mac, iPhone, iPad, Vision Pro", "Things Cloud, free, with its own sign-in"],
        [a(SP, "Super Productivity"), "Free, open source", "Windows, macOS, Linux, Android, iOS, web", "Dropbox, WebDAV or its own service"],
        [a(TASKS, "Tasks.org"), "Free, with optional subscriptions", "Android, iOS, desktop (alpha)", "Google Tasks, Microsoft To Do, CalDAV or its own cloud"],
        [a("/vs/apple-reminders", "Apple Reminders"), "Comes with the device", "iPhone, iPad, Mac", "iCloud. Without it, lists stay on the device."],
      ]) + `<p class="note">Checked against each app's website and help pages on ${CHECKED}. We make Dolisty. Prices are in US dollars and can differ by country.</p>`],
      ["Where Dolisty keeps your tasks", `<div class="prose">
<p>In one JSON file on your own device. You can back it up, open it in a text editor or delete it. On Windows it is <code>%APPDATA%\\Dolisty\\data.json</code>, on Linux <code>~/.local/share/Dolisty/data.json</code> and on a Mac <code>~/Library/Application Support/Dolisty/data.json</code>.</p>
<p>Dolisty has no analytics and sends no crash reports. The one thing its makers can hold is the encrypted file of a project you choose to share by invitation link, and the key to it stays in the link. The ${a("/trust", "privacy and trust page")} lists every connection the apps make.</p></div>`],
      ["How to sync without an account", `<ol class="prose">
<li><p><b>Same network:</b> turn on sync on each device and type the same pairing code. The devices find each other and swap changes directly. See ${a("/docs/sync/wifi-sync", "Wi-Fi sync")}.</p></li>
<li><p><b>Anywhere:</b> use storage you already have, such as Dropbox, Nextcloud or a NAS. Dolisty encrypts the file with your passphrase before it leaves the device. See ${a("/docs/sync/cloud-sync", "Cloud sync")}.</p></li></ol>`],
    ],
    faqs: [
      ["Is there a to-do list app that works offline?", `Yes. Dolisty works fully offline on every platform, the installed web app included, because the tasks are on your device and sync is optional.`],
      ["Which to-do app is the most private?", `Look for one that keeps tasks on your device and encrypts them before they sync. Dolisty and Super Productivity both do that, and both publish their source, so the claim can be checked.`],
      ["Can I use Todoist or TickTick without an account?", `Not as your regular app: both sync through their own servers and are built around an account.`],
      ["What happens to my tasks if Dolisty stops being developed?", `You keep them. The app goes on working offline, the tasks are in a plain JSON file, and they export to CSV and .ics. The source code stays free under the MIT license.`],
    ],
  },
];
