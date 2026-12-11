// The documentation's sections (the tabs under the header) and the order of
// their pages (the sidebar, and Previous / Next). Each slug is a file in
// docs/en/<section>/<slug>.html; each section has its overview in
// docs/en/<section>.html. Build with `node Scripts/website_docs.mjs`.
export const sections = [
  { slug: "getting-started", pages: ["install", "first-steps", "web-app", "phone-apps", "switching"] },
  { slug: "tasks", pages: ["quick-add", "task-window", "subtasks-and-mind-map", "dates-and-repeats", "reminders", "notes-files-comments", "bulk-undo-history", "templates"] },
  { slug: "organize", pages: ["smart-views", "projects-and-sections", "tags", "filters"] },
  { slug: "views", pages: ["list", "board", "calendar", "matrix", "timeline", "plan-my-day"] },
  { slug: "focus", pages: ["focus-timer", "habits", "karma", "statistics"] },
  { slug: "sync", pages: ["wifi-sync", "cloud-sync", "shared-projects"] },
  { slug: "integrations", pages: ["integrations-page", "calendar-feeds", "google-calendar", "assistant", "claude-mcp", "webhooks", "save-from-other-apps", "command-line"] },
  { slug: "data", pages: ["import", "export-and-backups", "privacy"] },
  { slug: "customize", pages: ["themes-and-appearance", "languages", "keyboard-shortcuts", "settings"] },
  { slug: "help", pages: ["troubleshooting", "whats-new"] },
];
