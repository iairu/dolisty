//! `dolisty mcp`: a Model Context Protocol server, so Claude (Claude
//! Desktop, Claude Code and other MCP clients) can read and manage tasks.
//!
//! Claude starts it as a local process and talks JSON-RPC over standard
//! input and output (the MCP stdio transport): no network port is opened.
//! It works on the same data file as the window and the command line, and
//! an open window merges the changes in, as it does for `dolisty add`.
//!
//! It is off until it is turned on in Integrations → AI apps (MCP). While it is
//! off the server refuses to start, and turning it off while Claude is
//! connected makes every further call fail. With "read only" on, the tools
//! that change tasks are not offered and are refused.

use crate::core::model::{AppData, Task};
use crate::core::ops::{self, AddContext, SortBy, View};
use crate::core::store::{self, Store};
use crate::core::sync::Tracker;
use crate::core::{filter, outline, parser, recurrence};
use chrono::{NaiveDate, NaiveDateTime};
use serde_json::{json, Map, Value};
use std::io::{BufRead, Write};

/// Protocol versions this server speaks, newest first.
const VERSIONS: [&str; 4] = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];

/// The server's name as Claude shows it, and the key used in its config.
pub const NAME: &str = "dolisty";

pub const OFF: &str =
    "AI access is turned off in Dolisty. Turn it on in Dolisty → Integrations → AI apps (MCP).";
const READ_ONLY: &str = "Dolisty lets AI apps read tasks only. Turn off \"Read only\" in Dolisty → Integrations → AI apps (MCP) to allow changes.";

/// The command Claude runs to start the server: this executable with `mcp`.
/// An AppImage runs from a temporary mount, so its own path is used instead.
pub fn command() -> String {
    if let Some(image) = std::env::var_os("APPIMAGE").filter(|v| !v.is_empty()) {
        return image.to_string_lossy().into_owned();
    }
    std::env::current_exe()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|_| "dolisty".into())
}

/// The block to paste into Claude Desktop's `claude_desktop_config.json`.
pub fn desktop_config(command: &str) -> String {
    let config = json!({ "mcpServers": { NAME: { "command": command, "args": ["mcp"] } } });
    serde_json::to_string_pretty(&config).unwrap_or_default()
}

/// The line that adds the server to Claude Code.
pub fn claude_code_command(command: &str) -> String {
    let quoted = if command.contains([' ', '\'', '"']) {
        format!("\"{command}\"")
    } else {
        command.to_string()
    };
    format!("claude mcp add --scope user {NAME} -- {quoted} mcp")
}

/// Where Claude Desktop keeps its settings file on this computer, if it
/// is installed. On Windows the Microsoft Store build keeps its own copy
/// inside its package folder, which wins over the usual one.
pub fn desktop_config_file() -> Option<std::path::PathBuf> {
    #[cfg(windows)]
    if let Some(local) = dirs::data_local_dir() {
        if let Ok(entries) = std::fs::read_dir(local.join("Packages")) {
            for e in entries.flatten() {
                if e.file_name().to_string_lossy().starts_with("Claude_") {
                    let dir = e.path().join("LocalCache").join("Roaming").join("Claude");
                    if dir.is_dir() {
                        return Some(dir.join("claude_desktop_config.json"));
                    }
                }
            }
        }
    }
    let dir = dirs::config_dir()?.join("Claude");
    dir.is_dir().then(|| dir.join("claude_desktop_config.json"))
}

/// Add (or update) Dolisty in a Claude Desktop settings file, keeping
/// everything else in it. Refuses to touch a file it cannot read as JSON.
pub fn add_to_desktop_config(file: &std::path::Path, command: &str) -> Result<(), String> {
    add_to_config(Client::ClaudeDesktop, file, command)
}

/// Apps that start MCP servers from a JSON settings file Dolisty can add
/// itself to. Claude Code and Codex are set up with a command instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Client {
    ClaudeDesktop,
    Cursor,
    VsCode,
    Windsurf,
    GeminiCli,
    LmStudio,
}

impl Client {
    pub const ALL: [Client; 6] = [
        Client::ClaudeDesktop,
        Client::Cursor,
        Client::VsCode,
        Client::Windsurf,
        Client::GeminiCli,
        Client::LmStudio,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Client::ClaudeDesktop => "Claude Desktop",
            Client::Cursor => "Cursor",
            Client::VsCode => "VS Code (GitHub Copilot)",
            Client::Windsurf => "Windsurf",
            Client::GeminiCli => "Gemini CLI",
            Client::LmStudio => "LM Studio",
        }
    }

    /// The settings file's name, and where the app opens it (in the
    /// app's own words, which are English).
    pub fn file_and_menu(self) -> (&'static str, &'static str) {
        match self {
            Client::ClaudeDesktop => (
                "claude_desktop_config.json",
                "Claude Desktop → Settings → Developer → Edit Config",
            ),
            Client::Cursor => (
                "~/.cursor/mcp.json",
                "Cursor Settings → MCP → Add new global MCP server",
            ),
            Client::VsCode => ("mcp.json", "Command Palette → MCP: Open User Configuration"),
            Client::Windsurf => (
                "~/.codeium/windsurf/mcp_config.json",
                "Windsurf Settings → Cascade → MCP servers",
            ),
            Client::GeminiCli => ("~/.gemini/settings.json", "gemini mcp list"),
            Client::LmStudio => ("mcp.json", "LM Studio → Program → Install → Edit mcp.json"),
        }
    }

    /// The key the servers are listed under.
    fn key(self) -> &'static str {
        match self {
            Client::VsCode => "servers",
            _ => "mcpServers",
        }
    }

    fn entry(self, command: &str) -> Value {
        match self {
            Client::VsCode => json!({ "type": "stdio", "command": command, "args": ["mcp"] }),
            _ => json!({ "command": command, "args": ["mcp"] }),
        }
    }

    /// The block to paste into the app's settings file.
    pub fn snippet(self, command: &str) -> String {
        let config = json!({ self.key(): { NAME: self.entry(command) } });
        serde_json::to_string_pretty(&config).unwrap_or_default()
    }

    /// The app's settings file, if the app is installed on this computer.
    pub fn config_file(self) -> Option<std::path::PathBuf> {
        let home = dirs::home_dir();
        let under_home = |dir: &[&str], file: &str| {
            let mut d = home.clone()?;
            for part in dir {
                d = d.join(part);
            }
            d.is_dir().then(|| d.join(file))
        };
        match self {
            Client::ClaudeDesktop => desktop_config_file(),
            Client::Cursor => under_home(&[".cursor"], "mcp.json"),
            Client::Windsurf => under_home(&[".codeium", "windsurf"], "mcp_config.json"),
            Client::GeminiCli => under_home(&[".gemini"], "settings.json"),
            Client::LmStudio => under_home(&[".lmstudio"], "mcp.json"),
            Client::VsCode => {
                let dir = dirs::config_dir()?.join("Code").join("User");
                dir.is_dir().then(|| dir.join("mcp.json"))
            }
        }
    }
}

fn read_config(file: &std::path::Path) -> Result<Value, String> {
    match std::fs::read_to_string(file) {
        Ok(text) if !text.trim().is_empty() => serde_json::from_str::<Value>(&text).map_err(|e| {
            format!(
                "{} is not valid JSON ({e}); add Dolisty to it by hand.",
                file.display()
            )
        }),
        Ok(_) => Ok(json!({})),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!({})),
        Err(e) => Err(format!("Could not read {}: {e}", file.display())),
    }
}

fn write_config(file: &std::path::Path, config: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    crate::core::safe_write::write(file, (text + "\n").as_bytes())
        .map_err(|e| format!("Could not write {}: {e}", file.display()))
}

/// Add (or update) Dolisty in an app's MCP settings file, keeping
/// everything else in it. Refuses to touch a file it cannot read as JSON
/// (VS Code's file may hold comments: then it is left for the person).
pub fn add_to_config(client: Client, file: &std::path::Path, command: &str) -> Result<(), String> {
    let mut config = read_config(file)?;
    let root = config.as_object_mut().ok_or_else(|| {
        format!(
            "{} is not a JSON object; add Dolisty to it by hand.",
            file.display()
        )
    })?;
    let servers = root.entry(client.key()).or_insert_with(|| json!({}));
    let servers = servers.as_object_mut().ok_or_else(|| {
        format!(
            "{} in {}'s settings is not an object.",
            client.key(),
            client.name()
        )
    })?;
    servers.insert(NAME.into(), client.entry(command));
    write_config(file, &config)
}

/// Take Dolisty out of an app's MCP settings file, keeping the rest.
pub fn remove_from_config(client: Client, file: &std::path::Path) -> Result<(), String> {
    let mut config = read_config(file)?;
    let removed = config
        .get_mut(client.key())
        .and_then(Value::as_object_mut)
        .and_then(|servers| servers.remove(NAME))
        .is_some();
    if removed {
        write_config(file, &config)?;
    }
    Ok(())
}

/// Whether the app's settings file already starts Dolisty.
pub fn in_config(client: Client, file: &std::path::Path) -> bool {
    read_config(file)
        .ok()
        .and_then(|c| c.get(client.key())?.get(NAME).cloned())
        .is_some()
}

/// The line that adds the server to OpenAI's Codex CLI.
pub fn codex_command(command: &str) -> String {
    let quoted = if command.contains([' ', '\'', '"']) {
        format!("\"{command}\"")
    } else {
        command.to_string()
    };
    format!("codex mcp add {NAME} -- {quoted} mcp")
}

/// Run the server until Claude closes standard input. Returns the exit code.
pub fn main() -> i32 {
    let store = Store::patient(store::data_dir(), store::PATIENCE);
    if store.needs_passcode() {
        eprintln!(
            "{} {}",
            crate::i18n::t(store::LOCKED_NOTE),
            crate::i18n::tf!("Set {name} to the passcode to use it from here.", name = store::PASSCODE_ENV)
        );
        return 1;
    }
    let (data, note) = store.load();
    if let Some(note) = note {
        eprintln!("{note}");
    }
    if store.unreadable() {
        return 1;
    }
    if !data.settings.mcp.enabled {
        eprintln!("{OFF}");
        return 1;
    }
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = handle_line(&line, &mut |f| with_data(&store, f)) {
            if writeln!(out, "{reply}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
    }
    0
}

/// Load the data fresh (the window or a phone may have changed it), run a
/// tool against it, and save if it changed anything.
fn with_data(store: &Store, f: &mut Work) -> Done {
    let (mut data, note) = store.load();
    if let Some(note) = note {
        return Err(note);
    }
    let mut tracker = Tracker::new(&data);
    let reminding = data.reminding();
    let result = f(&mut data);
    if let Ok((_, true)) = &result {
        tracker.stamp(&mut data);
        store
            .save(&data)
            .map_err(|e| format!("Could not save Dolisty's data: {e}"))?;
        crate::take_back_reminders(&reminding, &data);
    }
    result
}

/// A tool's answer and whether it changed the data, or what went wrong.
type Done = Result<(Value, bool), String>;
/// Work on the data: a tool call, or a look at the settings.
type Work<'a> = dyn FnMut(&mut AppData) -> Done + 'a;
/// Hands the data to some work (see `with_data`).
type Runner<'a> = dyn FnMut(&mut Work) -> Done + 'a;

/// Answer one line of JSON-RPC. `None` for notifications, which get no
/// answer. `run` gives a tool call the data (see `with_data`).
pub fn handle_line(line: &str, run: &mut Runner) -> Option<String> {
    let msg: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => {
            return Some(error(Value::Null, -32700, &format!("Parse error: {e}")).to_string())
        }
    };
    // A batch (2025-03-26 allowed them): answer each request in it.
    if let Value::Array(items) = &msg {
        let answers: Vec<Value> = items.iter().filter_map(|m| handle(m, run)).collect();
        return (!answers.is_empty()).then(|| Value::Array(answers).to_string());
    }
    handle(&msg, run).map(|v| v.to_string())
}

fn handle(msg: &Value, run: &mut Runner) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    // Notifications (initialized, cancelled…) and answers need no reply.
    let id = id?;
    let result = match method {
        "initialize" => {
            let asked = params
                .get("protocolVersion")
                .and_then(Value::as_str)
                .unwrap_or("");
            let version = VERSIONS
                .iter()
                .find(|v| **v == asked)
                .unwrap_or(&VERSIONS[0]);
            json!({
                "protocolVersion": version,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": {
                    "name": NAME,
                    "title": "Dolisty",
                    "version": env!("CARGO_PKG_VERSION"),
                },
                "instructions": INSTRUCTIONS,
            })
        }
        "ping" => json!({}),
        "tools/list" => {
            let mut read_only = false;
            let _ = run(&mut |d: &mut AppData| {
                read_only = d.settings.mcp.read_only;
                Ok((Value::Null, false))
            });
            json!({ "tools": tools(read_only) })
        }
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            if !tools(false).iter().any(|t| t["name"] == name) {
                return Some(error(id, -32602, &format!("Unknown tool: {name}")));
            }
            let now = ops::now();
            let outcome = run(&mut |d: &mut AppData| {
                if !d.settings.mcp.enabled {
                    return Err(OFF.into());
                }
                if d.settings.mcp.read_only && !READ_TOOLS.contains(&name) {
                    return Err(READ_ONLY.into());
                }
                call(d, name, &args, now)
            });
            match outcome {
                Ok((value, _)) => json!({
                    "content": [{ "type": "text", "text": pretty(&value) }],
                    "structuredContent": structured(value),
                    "isError": false,
                }),
                Err(e) => json!({
                    "content": [{ "type": "text", "text": e }],
                    "isError": true,
                }),
            }
        }
        // Not offered, but some clients ask anyway.
        "resources/list" => json!({ "resources": [] }),
        "resources/templates/list" => json!({ "resourceTemplates": [] }),
        "prompts/list" => json!({ "prompts": [] }),
        _ => return Some(error(id, -32601, &format!("Method not found: {method}"))),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

fn error(id: Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

/// Structured content must be an object.
fn structured(v: Value) -> Value {
    match v {
        Value::Object(_) => v,
        other => json!({ "result": other }),
    }
}

const INSTRUCTIONS: &str = "Dolisty is the user's to-do list. Tasks have a title, notes, \
a priority (1 highest to 4 none), a due date and time, a deadline, a project, tags and \
subtasks. Ids are UUIDs; the first characters are enough when they are unique. add_task \
reads Dolisty's quick-add syntax: 'Call Anna tomorrow 9am p1 #Work @phone every monday'. \
Prefer list_tasks with a view or query over fetching everything. Ask before deleting.";

/// The tools that only read.
const READ_TOOLS: [&str; 3] = ["list_tasks", "get_task", "list_projects"];

fn tools(read_only: bool) -> Vec<Value> {
    let id = json!({ "type": "string", "description": "The task's id, or its first characters." });
    let read =
        |title: &str| json!({ "title": title, "readOnlyHint": true, "openWorldHint": false });
    let write = |title: &str, destructive: bool| json!({ "title": title, "readOnlyHint": false, "destructiveHint": destructive, "openWorldHint": false });
    let mut all = vec![
        json!({
            "name": "list_tasks",
            "description": "List tasks. Without arguments: today's and overdue open tasks. \
                Give a view, or a filter query in Dolisty's query language: conditions such as \
                today, tomorrow, overdue, 'no date', 'next 7 days', 'date before: friday', \
                deadline, p1..p4, #Project, /Section, @tag, 'assigned to me', +Name, unassigned, recurring, someday, subtask, \
                completed, 'search: words', joined with & (and), | (or), ! (not) and brackets, \
                e.g. '(today | overdue) & @work'.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "view": { "type": "string", "enum": ["today", "inbox", "upcoming", "someday", "all", "completed"],
                              "description": "today (with overdue), inbox (no project), upcoming (dated), someday, all open tasks, or completed tasks." },
                    "query": { "type": "string", "description": "A filter query; used instead of view." },
                    "project": { "type": "string", "description": "Only tasks in this project (by name)." },
                    "limit": { "type": "integer", "minimum": 1, "description": "At most this many tasks (default 200)." }
                }
            },
            "annotations": read("List tasks"),
        }),
        json!({
            "name": "get_task",
            "description": "One task with everything about it: notes, subtasks, comments, repeat rule, reminders.",
            "inputSchema": { "type": "object", "properties": { "id": id }, "required": ["id"] },
            "annotations": read("Get a task"),
        }),
        json!({
            "name": "list_projects",
            "description": "Projects with their sections and how many open tasks each has.",
            "inputSchema": { "type": "object", "properties": {} },
            "annotations": read("List projects"),
        }),
        json!({
            "name": "add_task",
            "description": "Add a task. The text is read with Dolisty's quick-add syntax: dates and \
                times ('tomorrow 9am', 'fri', '20.12.'), p1-p4, #Project (made if missing), @tag, \
                {deadline}, 'for 30m', 'every monday'. Give parent_id to add a subtask.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "text": { "type": "string", "description": "The task, in quick-add syntax." },
                    "notes": { "type": "string" },
                    "project": { "type": "string", "description": "Project name, if not given with # in the text. Made if missing." },
                    "parent_id": { "type": "string", "description": "Add as a subtask of this task." }
                },
                "required": ["text"]
            },
            "annotations": write("Add a task", false),
        }),
        json!({
            "name": "add_task_list",
            "description": "Add many tasks at once from a dashed or indented list; indented lines become \
                subtasks of the line above, and each line reads quick-add syntax.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "list": { "type": "string", "description": "One task per line, e.g. '- Trip\\n\\t- Book flights fri\\n\\t- Pack'." },
                    "project": { "type": "string", "description": "Project name for all of them. Made if missing." }
                },
                "required": ["list"]
            },
            "annotations": write("Add a list of tasks", false),
        }),
        json!({
            "name": "update_task",
            "description": "Change a task. Only the fields given change. Dates take YYYY-MM-DD or words \
                such as 'tomorrow' or 'next friday'; an empty string clears a date, time, deadline, \
                project or notes.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "id": id,
                    "title": { "type": "string" },
                    "notes": { "type": "string" },
                    "priority": { "type": "integer", "minimum": 1, "maximum": 4, "description": "1 highest, 4 none." },
                    "due_date": { "type": "string" },
                    "due_time": { "type": "string", "description": "HH:MM, or words such as '3pm'." },
                    "deadline": { "type": "string" },
                    "duration_minutes": { "type": "integer", "minimum": 0, "description": "0 clears it." },
                    "project": { "type": "string", "description": "Move to this project (made if missing); empty moves to the Inbox." },
                    "tags": { "type": "array", "items": { "type": "string" }, "description": "Replaces the tags." },
                    "assignee": { "type": "string", "description": "Who the task is for, by name; empty unassigns it." },
                    "someday": { "type": "boolean" }
                },
                "required": ["id"]
            },
            "annotations": write("Update a task", false),
        }),
        json!({
            "name": "complete_task",
            "description": "Tick a task off (done true, the default) or back on (done false). \
                Completing a repeating task makes its next occurrence.",
            "inputSchema": {
                "type": "object",
                "properties": { "id": id, "done": { "type": "boolean" } },
                "required": ["id"]
            },
            "annotations": write("Complete a task", false),
        }),
        json!({
            "name": "delete_task",
            "description": "Delete a task and all its subtasks. Ask the user first.",
            "inputSchema": { "type": "object", "properties": { "id": id }, "required": ["id"] },
            "annotations": write("Delete a task", true),
        }),
        json!({
            "name": "add_project",
            "description": "Make a project (or return the one that already has this name).",
            "inputSchema": {
                "type": "object",
                "properties": { "name": { "type": "string" } },
                "required": ["name"]
            },
            "annotations": write("Add a project", false),
        }),
    ];
    if read_only {
        all.retain(|t| READ_TOOLS.contains(&t["name"].as_str().unwrap_or("")));
    }
    all
}

/// Run one tool. Public for the tests.
pub fn call(data: &mut AppData, name: &str, args: &Value, now: NaiveDateTime) -> Done {
    let today = now.date();
    let text = |key: &str| args.get(key).and_then(Value::as_str);
    match name {
        "list_tasks" => {
            let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(200) as usize;
            let project = match text("project").map(str::trim).filter(|s| !s.is_empty()) {
                Some(p) => Some(
                    data.project_by_name(p)
                        .map(|p| p.id.clone())
                        .ok_or_else(|| format!("No project is called {p}."))?,
                ),
                None => None,
            };
            let mut tasks: Vec<&Task> =
                if let Some(q) = text("query").filter(|q| !q.trim().is_empty()) {
                    let q = filter::parse(q, today)?;
                    let completed = q.wants_completed();
                    data.tasks
                        .iter()
                        .filter(|t| (completed || !t.is_checked) && q.matches(data, t, now))
                        .collect()
                } else {
                    match text("view").unwrap_or(if project.is_some() { "all" } else { "today" }) {
                        "today" => data.view_tasks(&View::Today, today, false),
                        "inbox" => data.view_tasks(&View::Inbox, today, false),
                        "upcoming" => data.view_tasks(&View::Upcoming, today, false),
                        "someday" => data.view_tasks(&View::Someday, today, false),
                        "all" => data.tasks.iter().filter(|t| !t.is_checked).collect(),
                        "completed" => data.tasks.iter().filter(|t| t.is_checked).collect(),
                        other => return Err(format!("Unknown view: {other}")),
                    }
                };
            if let Some(p) = &project {
                tasks.retain(|t| t.project_id.as_deref() == Some(p.as_str()));
            }
            data.sort_tasks(&mut tasks, SortBy::Date);
            let total = tasks.len();
            let list: Vec<Value> = tasks.iter().take(limit).map(|t| summary(data, t)).collect();
            Ok((
                json!({ "count": total, "shown": list.len(), "tasks": list, "today": today.to_string() }),
                false,
            ))
        }
        "get_task" => {
            let id = find(data, text("id"))?;
            let t = data.task(&id).ok_or("Task not found.")?;
            Ok((detail(data, t), false))
        }
        "list_projects" => {
            let mut projects: Vec<_> = data.projects.iter().collect();
            projects.sort_by(|a, b| a.sort_order.total_cmp(&b.sort_order));
            let open = |p: Option<&str>| {
                data.tasks
                    .iter()
                    .filter(|t| !t.is_checked && t.project_id.as_deref() == p)
                    .count()
            };
            let list: Vec<Value> = projects
                .iter()
                .map(|p| {
                    let sections: Vec<&str> = data
                        .sections_of(&p.id)
                        .iter()
                        .map(|s| s.name.as_str())
                        .collect();
                    json!({
                        "id": p.id, "name": p.name, "colour": p.color,
                        "favourite": p.is_favorite, "sections": sections,
                        "open_tasks": open(Some(&p.id)),
                    })
                })
                .collect();
            Ok((
                json!({ "inbox_open_tasks": open(None), "projects": list }),
                false,
            ))
        }
        "add_task" => {
            let body = text("text").map(str::trim).unwrap_or_default();
            if body.is_empty() {
                return Err("The task needs some text.".into());
            }
            let mut ctx = AddContext::default();
            if let Some(parent) = text("parent_id").filter(|s| !s.trim().is_empty()) {
                ctx.parent_id = Some(find(data, Some(parent))?);
            }
            if let Some(p) = text("project").map(str::trim).filter(|s| !s.is_empty()) {
                ctx.project_id = Some(project_id(data, p));
            }
            let parsed = parser::parse_in(body, now, &data.project_names());
            let id = data
                .add_parsed(parsed, &ctx)
                .ok_or("The task needs some text.")?;
            if let Some(notes) = text("notes").filter(|n| !n.trim().is_empty()) {
                let notes = notes.to_string();
                data.edit(&id, "notes", |t| t.notes = notes);
            }
            let t = data.task(&id).ok_or("Lost the new task.")?;
            Ok((json!({ "added": summary(data, t) }), true))
        }
        "add_task_list" => {
            let list = text("list").unwrap_or_default();
            let mut ctx = AddContext::default();
            if let Some(p) = text("project").map(str::trim).filter(|s| !s.is_empty()) {
                ctx.project_id = Some(project_id(data, p));
            }
            let before: Vec<String> = data.tasks.iter().map(|t| t.id.clone()).collect();
            let n = outline::add(data, list, &ctx, now);
            let added: Vec<Value> = data
                .tasks
                .iter()
                .filter(|t| !before.contains(&t.id))
                .map(|t| summary(data, t))
                .collect();
            Ok((json!({ "added_count": n, "added": added }), n > 0))
        }
        "update_task" => {
            let id = find(data, text("id"))?;
            let mut changed = Vec::new();
            if let Some(title) = text("title") {
                let title = title.trim().to_string();
                if title.is_empty() {
                    return Err("The title cannot be empty.".into());
                }
                data.edit(&id, "title", |t| t.title = title);
                changed.push("title");
            }
            if let Some(notes) = text("notes") {
                let notes = notes.to_string();
                data.edit(&id, "notes", |t| t.notes = notes);
                changed.push("notes");
            }
            if let Some(p) = args.get("priority") {
                let p = p
                    .as_u64()
                    .filter(|p| (1..=4).contains(p))
                    .ok_or("Priority is 1 to 4.")? as u8;
                data.edit(&id, "priority", |t| t.priority = p);
                changed.push("priority");
            }
            if let Some(d) = text("due_date") {
                let d = day(d, now)?;
                data.edit(&id, "dueDate", |t| {
                    t.due_date = d;
                    if d.is_some() {
                        t.someday = false;
                    }
                });
                changed.push("due_date");
            }
            if let Some(time) = text("due_time") {
                let time = if time.trim().is_empty() {
                    None
                } else {
                    Some(
                        recurrence::parse_time(time)
                            .ok_or_else(|| format!("Not a time: {time}"))?,
                    )
                };
                data.edit(&id, "dueTime", |t| t.due_time = time);
                changed.push("due_time");
            }
            if let Some(d) = text("deadline") {
                let d = day(d, now)?;
                data.edit(&id, "deadline", |t| t.deadline = d);
                changed.push("deadline");
            }
            if let Some(m) = args.get("duration_minutes") {
                let m = m.as_u64().ok_or("duration_minutes is a whole number.")? as u32;
                data.edit(&id, "duration", |t| t.duration = (m > 0).then_some(m));
                changed.push("duration");
            }
            if let Some(tags) = args.get("tags") {
                let tags: Vec<String> = tags
                    .as_array()
                    .ok_or("tags is a list of words.")?
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|s| s.trim().trim_start_matches('@').to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                data.edit(&id, "tags", |t| t.tags = tags);
                changed.push("tags");
            }
            if let Some(name) = args.get("assignee") {
                let name = name.as_str().ok_or("assignee is a name.")?;
                let name = name.trim().trim_start_matches('+').trim();
                let name = (!name.is_empty()).then(|| data.member_name(name));
                data.edit(&id, "assignee", |t| t.assignee = name);
                changed.push("assignee");
            }
            if let Some(s) = args.get("someday").and_then(Value::as_bool) {
                data.edit(&id, "someday", |t| {
                    t.someday = s;
                    if s {
                        t.due_date = None;
                        t.due_time = None;
                    }
                });
                changed.push("someday");
            }
            if let Some(p) = text("project") {
                let target = match p.trim() {
                    "" => None,
                    name => Some(project_id(data, name)),
                };
                let current = data.task(&id).and_then(|t| t.project_id.clone());
                if current != target {
                    data.move_task(&id, target, None);
                }
                changed.push("project");
            }
            if changed.is_empty() {
                return Err("Nothing to change: give at least one field.".into());
            }
            let t = data.task(&id).ok_or("Task not found.")?;
            Ok((
                json!({ "changed": changed, "task": summary(data, t) }),
                true,
            ))
        }
        "complete_task" => {
            let id = find(data, text("id"))?;
            let done = args.get("done").and_then(Value::as_bool).unwrap_or(true);
            let t = data.task(&id).ok_or("Task not found.")?;
            if t.is_checked == done {
                let state = if done { "already done" } else { "already open" };
                return Ok((json!({ "task": summary(data, t), "note": state }), false));
            }
            let got = data.toggle(&id, now);
            let mut out = Map::new();
            if let Some(t) = data.task(&id) {
                out.insert("task".into(), summary(data, t));
            }
            if let Some(next) = got.next_id.as_deref().and_then(|n| data.task(n)) {
                out.insert("next_occurrence".into(), summary(data, next));
            }
            Ok((Value::Object(out), true))
        }
        "delete_task" => {
            let id = find(data, text("id"))?;
            let title = data.task(&id).map(|t| t.title.clone()).unwrap_or_default();
            let n = data.delete_task(&id);
            Ok((json!({ "deleted": title, "tasks_removed": n }), n > 0))
        }
        "add_project" => {
            let name = text("name").map(str::trim).unwrap_or_default();
            if name.is_empty() {
                return Err("The project needs a name.".into());
            }
            let existed = data.project_by_name(name).is_some();
            let id = project_id(data, name);
            Ok((
                json!({ "id": id, "name": name, "created": !existed }),
                !existed,
            ))
        }
        _ => Err(format!("Unknown tool: {name}")),
    }
}

/// The project with this name, made if there is none.
fn project_id(data: &mut AppData, name: &str) -> String {
    match data.project_by_name(name) {
        Some(p) => p.id.clone(),
        None => data.add_project(name, crate::core::model::DEFAULT_GROUP),
    }
}

/// The task an id, or the start of one, points at.
fn find(data: &AppData, key: Option<&str>) -> Result<String, String> {
    let key = key
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .ok_or("Give the task's id.")?;
    if let Some(t) = data.task(key) {
        return Ok(t.id.clone());
    }
    let hits: Vec<&Task> = data
        .tasks
        .iter()
        .filter(|t| t.id.starts_with(key))
        .collect();
    match hits.as_slice() {
        [one] => Ok(one.id.clone()),
        [] => Err(format!("No task has an id starting with {key}.")),
        _ => Err(format!(
            "{} tasks have ids starting with {key}; give more of it.",
            hits.len()
        )),
    }
}

/// A date given as YYYY-MM-DD or in words; empty clears it.
fn day(text: &str, now: NaiveDateTime) -> Result<Option<NaiveDate>, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    if let Ok(d) = NaiveDate::parse_from_str(text, "%Y-%m-%d") {
        return Ok(Some(d));
    }
    // Quick add reads dates out of a line: give it one and keep the date.
    let parsed = parser::parse(&format!("x {text}"), now);
    match parsed.due_date {
        Some(d) if parsed.title.trim() == "x" => Ok(Some(d)),
        _ => Err(format!("Not a date: {text}. Use YYYY-MM-DD.")),
    }
}

fn summary(data: &AppData, t: &Task) -> Value {
    let mut m = Map::new();
    m.insert("id".into(), json!(t.id));
    m.insert("title".into(), json!(t.title));
    m.insert("done".into(), json!(t.is_checked));
    if t.priority < 4 {
        m.insert("priority".into(), json!(t.priority));
    }
    if let Some(d) = t.due_date {
        m.insert("due_date".into(), json!(d.to_string()));
    }
    if let Some(time) = &t.due_time {
        m.insert("due_time".into(), json!(time));
    }
    if let Some(d) = t.deadline {
        m.insert("deadline".into(), json!(d.to_string()));
    }
    if let Some(min) = t.duration {
        m.insert("duration_minutes".into(), json!(min));
    }
    if t.project_id.is_some() {
        m.insert(
            "project".into(),
            json!(data.project_name(t.project_id.as_deref())),
        );
    }
    if let Some(s) = t
        .section_id
        .as_deref()
        .and_then(|s| data.sections.iter().find(|x| x.id == s))
    {
        m.insert("section".into(), json!(s.name));
    }
    if !t.tags.is_empty() {
        m.insert("tags".into(), json!(t.tags));
    }
    if let Some(a) = &t.assignee {
        m.insert("assignee".into(), json!(a));
    }
    if let Some(p) = &t.parent_id {
        m.insert("parent_id".into(), json!(p));
    }
    if let Some(rule) = t.recurrence_rule.as_ref().filter(|_| t.is_recurring) {
        m.insert("repeats".into(), json!(recurrence::describe(rule)));
    }
    if t.someday {
        m.insert("someday".into(), json!(true));
    }
    let (done, total) = data.subtask_progress(&t.id);
    if total > 0 {
        m.insert("subtasks".into(), json!(format!("{done}/{total} done")));
    }
    if !t.notes.is_empty() {
        m.insert("has_notes".into(), json!(true));
    }
    Value::Object(m)
}

fn detail(data: &AppData, t: &Task) -> Value {
    let mut v = summary(data, t);
    let m = v.as_object_mut().expect("summary is an object");
    m.remove("has_notes");
    if !t.notes.is_empty() {
        m.insert("notes".into(), json!(t.notes));
    }
    m.insert("created".into(), json!(t.created_date.to_rfc3339()));
    if let Some(at) = t.completed_at {
        m.insert("completed_at".into(), json!(at.to_rfc3339()));
    }
    if !t.reminders.is_empty() {
        let r: Vec<String> = t
            .reminders
            .iter()
            .map(|r| ops::describe_reminder(*r))
            .collect();
        m.insert("reminders".into(), json!(r));
    }
    let subtasks: Vec<Value> = data
        .children(&t.id)
        .iter()
        .map(|c| summary(data, c))
        .collect();
    if !subtasks.is_empty() {
        m.insert("subtasks".into(), json!(subtasks));
    }
    if !t.comments.is_empty() {
        m.insert(
            "comments".into(),
            serde_json::to_value(&t.comments).unwrap_or(Value::Null),
        );
    }
    if !t.attachments.is_empty() {
        let files: Vec<&str> = t
            .attachments
            .iter()
            .map(|a| store::attachment_label(a))
            .collect();
        m.insert("attachments".into(), json!(files));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Talk to the server as Claude would, over one in-memory data set.
    fn session(data: &mut AppData, line: Value) -> Option<Value> {
        let mut run = |f: &mut Work<'_>| f(data);
        handle_line(&line.to_string(), &mut run).map(|s| serde_json::from_str(&s).unwrap())
    }

    fn tool(data: &mut AppData, name: &str, args: Value) -> Value {
        let reply = session(
            data,
            json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": { "name": name, "arguments": args } }),
        )
        .unwrap();
        reply["result"].clone()
    }

    fn on() -> AppData {
        let mut d = AppData::default();
        d.settings.mcp.enabled = true;
        d
    }

    #[test]
    fn adds_itself_to_each_app_and_back_out() {
        let dir = std::env::temp_dir().join(format!("dolisty-mcp-{}", uuid::Uuid::new_v4()));
        for client in Client::ALL {
            let file = dir.join(format!("{client:?}.json"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(
                &file,
                r#"{"theme":"dark","KEY":{"other":{"command":"x"}}}"#.replace("KEY", client.key()),
            )
            .unwrap();
            assert!(!in_config(client, &file));
            add_to_config(client, &file, "/opt/dolisty").unwrap();
            assert!(in_config(client, &file));
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
            assert_eq!(v["theme"], "dark", "the rest is kept");
            assert_eq!(v[client.key()]["other"]["command"], "x");
            assert_eq!(v[client.key()][NAME]["args"][0], "mcp");
            if client == Client::VsCode {
                assert_eq!(v["servers"][NAME]["type"], "stdio");
            }
            assert!(client.snippet("/opt/dolisty").contains(client.key()));
            remove_from_config(client, &file).unwrap();
            assert!(!in_config(client, &file));
            let v: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
            assert_eq!(v[client.key()]["other"]["command"], "x");
        }
        // A file with comments is not JSON: it is left alone.
        let file = dir.join("comments.json");
        std::fs::write(&file, "// mine\n{}").unwrap();
        assert!(add_to_config(Client::VsCode, &file, "d").is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "// mine\n{}");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(
            codex_command("/opt/My Apps/dolisty"),
            "codex mcp add dolisty -- \"/opt/My Apps/dolisty\" mcp"
        );
    }

    #[test]
    fn off_by_default() {
        assert!(!AppData::default().settings.mcp.enabled);
        let mut d = AppData::default();
        let r = tool(&mut d, "list_tasks", json!({}));
        assert_eq!(r["isError"], true);
        assert!(r["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("turned off"));
    }

    #[test]
    fn handshake() {
        let mut d = on();
        let r = session(
            &mut d,
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
                    "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "claude", "version": "1" } } }),
        )
        .unwrap();
        assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(r["result"]["serverInfo"]["name"], "dolisty");
        // An unknown version gets the newest.
        let r = session(&mut d, json!({ "jsonrpc": "2.0", "id": 2, "method": "initialize", "params": { "protocolVersion": "1999-01-01" } })).unwrap();
        assert_eq!(r["result"]["protocolVersion"], VERSIONS[0]);
        // Notifications get no answer.
        assert!(session(
            &mut d,
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })
        )
        .is_none());
        let r = session(
            &mut d,
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/list" }),
        )
        .unwrap();
        assert_eq!(r["result"]["tools"].as_array().unwrap().len(), 9);
        let r = session(
            &mut d,
            json!({ "jsonrpc": "2.0", "id": 4, "method": "nope" }),
        )
        .unwrap();
        assert_eq!(r["error"]["code"], -32601);
        let mut run = |f: &mut Work<'_>| f(&mut d);
        let r: Value = serde_json::from_str(&handle_line("{oops", &mut run).unwrap()).unwrap();
        assert_eq!(r["error"]["code"], -32700);
    }

    #[test]
    fn read_only_hides_and_refuses_changes() {
        let mut d = on();
        d.settings.mcp.read_only = true;
        let r = session(
            &mut d,
            json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/list" }),
        )
        .unwrap();
        let names: Vec<&str> = r["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert_eq!(names, READ_TOOLS);
        let r = tool(&mut d, "add_task", json!({ "text": "x" }));
        assert_eq!(r["isError"], true);
        assert!(d.tasks.is_empty());
        assert_eq!(tool(&mut d, "list_tasks", json!({}))["isError"], false);
    }

    #[test]
    fn add_list_update_complete_delete() {
        let mut d = on();
        let r = tool(
            &mut d,
            "add_task",
            json!({ "text": "Pay rent today p1 #Home @bills", "notes": "IBAN in the email" }),
        );
        assert_eq!(r["isError"], false, "{r}");
        let added = &r["structuredContent"]["added"];
        assert_eq!(added["title"], "Pay rent");
        assert_eq!(added["priority"], 1);
        assert_eq!(added["project"], "Home");
        let id = added["id"].as_str().unwrap().to_string();
        assert_eq!(d.tasks[0].notes, "IBAN in the email");

        let sub = tool(
            &mut d,
            "add_task",
            json!({ "text": "Find the IBAN", "parent_id": &id[..8] }),
        );
        assert_eq!(sub["structuredContent"]["added"]["parent_id"], id.as_str());

        let listed = tool(&mut d, "list_tasks", json!({ "query": "@bills" }));
        assert_eq!(listed["structuredContent"]["count"], 1);
        let listed = tool(&mut d, "list_tasks", json!({ "project": "Home" }));
        assert_eq!(listed["structuredContent"]["count"], 2);

        let up = tool(
            &mut d,
            "update_task",
            json!({ "id": id, "title": "Pay the rent", "due_date": "2026-03-10", "priority": 2, "tags": ["@money"], "project": "" }),
        );
        assert_eq!(up["isError"], false, "{up}");
        let t = d.task(&id).unwrap();
        assert_eq!(
            (t.title.as_str(), t.priority, t.project_id.clone()),
            ("Pay the rent", 2, None)
        );
        assert_eq!(t.due_date, NaiveDate::from_ymd_opt(2026, 3, 10));
        assert_eq!(t.tags, vec!["money".to_string()]);
        let up = tool(
            &mut d,
            "update_task",
            json!({ "id": id, "due_date": "tomorrow" }),
        );
        let tomorrow = (ops::today() + chrono::Duration::days(1)).to_string();
        assert_eq!(
            up["structuredContent"]["task"]["due_date"],
            tomorrow.as_str(),
            "{up}"
        );
        assert_eq!(
            tool(
                &mut d,
                "update_task",
                json!({ "id": id, "due_date": "blah blah" })
            )["isError"],
            true
        );

        let got = tool(&mut d, "get_task", json!({ "id": id }));
        assert_eq!(got["structuredContent"]["notes"], "IBAN in the email");
        assert_eq!(
            got["structuredContent"]["subtasks"]
                .as_array()
                .unwrap()
                .len(),
            1
        );

        let done = tool(&mut d, "complete_task", json!({ "id": id }));
        assert_eq!(done["structuredContent"]["task"]["done"], true, "{done}");
        assert!(d.task(&id).unwrap().is_checked);

        let gone = tool(&mut d, "delete_task", json!({ "id": id }));
        assert_eq!(gone["structuredContent"]["tasks_removed"], 2);
        assert!(d.tasks.is_empty());
    }

    #[test]
    fn projects_and_lists() {
        let mut d = on();
        let r = tool(&mut d, "add_project", json!({ "name": "Trip" }));
        assert_eq!(r["structuredContent"]["created"], true);
        let r = tool(&mut d, "add_project", json!({ "name": "Trip" }));
        assert_eq!(r["structuredContent"]["created"], false);
        let r = tool(
            &mut d,
            "add_task_list",
            json!({ "list": "- Book flights\n\t- Compare prices\n- Pack", "project": "Trip" }),
        );
        assert_eq!(r["structuredContent"]["added_count"], 3, "{r}");
        let r = tool(&mut d, "list_projects", json!({}));
        assert_eq!(r["structuredContent"]["projects"][0]["open_tasks"], 3);
        assert_eq!(
            tool(&mut d, "list_tasks", json!({ "project": "Nope" }))["isError"],
            true
        );
    }

    #[test]
    fn adds_itself_to_claude_desktop() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("Claude").join("claude_desktop_config.json");
        add_to_desktop_config(&file, "/bin/dolisty").unwrap();
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(v["mcpServers"]["dolisty"]["command"], "/bin/dolisty");
        // Other servers and settings stay.
        std::fs::write(
            &file,
            r#"{"mcpServers":{"other":{"command":"x"}},"theme":"dark"}"#,
        )
        .unwrap();
        add_to_desktop_config(&file, "/bin/dolisty").unwrap();
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(v["mcpServers"]["other"]["command"], "x");
        assert_eq!(v["theme"], "dark");
        assert_eq!(v["mcpServers"]["dolisty"]["args"][0], "mcp");
        // A broken file is left alone.
        std::fs::write(&file, "{ not json").unwrap();
        assert!(add_to_desktop_config(&file, "/bin/dolisty").is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "{ not json");
    }

    #[test]
    fn config_snippets() {
        let c = desktop_config("C:\\Program Files\\Dolisty\\dolisty.exe");
        let v: Value = serde_json::from_str(&c).unwrap();
        assert_eq!(v["mcpServers"]["dolisty"]["args"][0], "mcp");
        assert_eq!(
            v["mcpServers"]["dolisty"]["command"],
            "C:\\Program Files\\Dolisty\\dolisty.exe"
        );
        assert_eq!(
            claude_code_command("/Applications/Dolisty.app/Contents/MacOS/dolisty"),
            "claude mcp add --scope user dolisty -- /Applications/Dolisty.app/Contents/MacOS/dolisty mcp"
        );
        assert!(claude_code_command("C:\\Program Files\\x.exe")
            .contains("\"C:\\Program Files\\x.exe\" mcp"));
    }
}
