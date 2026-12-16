//! K87: what a tool call says about the work, as counts and fixed words for the bubble. Never a path, a
//! description or a command's arguments; a file's name only when it is a code file, and of the agent's own words only its
//! task's name.

use super::event::clean_short_text;
use super::hook_command::read_command;
use super::hook_fields::tool_group;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, rename_all = "camelCase")]
pub struct AgentDetails {
    /// The name of the code file it reads or edits.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    /// What a command does: "test" | "build".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub work: Option<String>,
    /// The command's name from a fixed list (`git commit`), without what follows it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edit: Option<EditCount>,
    /// A test command ended: what each runner counted. Empty when its output does not say.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tests: Option<Vec<TestCount>>,
    /// The whole to-do list: done, total.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub todos: Option<[u32; 2]>,
    /// One task of the list: its id and its new status.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task: Option<[String; 2]>,
    /// The name of that task, or of the one in progress in the whole list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub task_title: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EditCount {
    /// A hash of the path, only to count each file once.
    pub key: String,
    pub added: u32,
    pub removed: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct TestCount {
    pub runner: String,
    pub passed: u32,
    pub failed: u32,
}

const RUNNERS: [&str; 5] = ["cargo", "node", "js", "pytest", "nextest"];
const TASK_STATUSES: [&str; 4] = ["pending", "in_progress", "completed", "deleted"];

/// Claude Code's field names, which Codex, Qwen Code and others share in part; what is missing is left out.
pub(super) fn details_from_payload(raw: &Value) -> Option<AgentDetails> {
    let tool = raw.get("tool_name")?.as_str()?;
    let input = raw.get("tool_input").unwrap_or(&Value::Null);
    let response = raw.get("tool_response");
    let mut d = AgentDetails::default();
    match tool_group(tool) {
        group @ ("edit" | "read") => {
            let path = input.get("file_path").or_else(|| input.get("notebook_path"))?.as_str()?;
            d.file = shown_name(path);
            if let (true, Some(response)) = (group == "edit", response) {
                let (added, removed) = changed_lines(response);
                d.edit = Some(EditCount { key: path_key(path), added, removed });
            }
        }
        "command" => {
            let (work, command) = read_command(&command_text(input));
            d.work = work.map(str::to_string);
            d.command = command;
            let output = response.map(output_text).or_else(|| raw.get("error")?.as_str().map(str::to_string));
            if let (Some("test"), Some(output)) = (d.work.as_deref(), output) {
                d.tests = Some(count_tests(&output));
            }
        }
        // A helper's own list is not the turn's.
        "todo" if raw.get("agent_id").is_none() => read_todo(&mut d, input, response),
        _ => {}
    }
    (d != AgentDetails::default()).then_some(d)
}

/// Details that came from another process: the same rules again, anything else is dropped.
pub(super) fn clean_details(d: AgentDetails) -> Option<AgentDetails> {
    let known = |list: &[&str], v: &str| list.contains(&v);
    let clean = AgentDetails {
        file: d.file.as_deref().and_then(shown_name),
        work: d.work.filter(|w| known(&["test", "build"], w)),
        command: d.command.filter(|c| read_command(c).1.as_ref() == Some(c)),
        edit: d.edit.filter(|e| e.key.len() <= 16),
        tests: d.tests.map(|t| t.into_iter().filter(|c| known(&RUNNERS, &c.runner)).take(RUNNERS.len()).collect()),
        todos: d.todos,
        task: d.task.filter(|[id, status]| id.len() <= 48 && known(&TASK_STATUSES, status)),
        task_title: d.task_title.as_deref().and_then(shown_title),
    };
    (clean != AgentDetails::default()).then_some(clean)
}

fn read_todo(d: &mut AgentDetails, input: &Value, response: Option<&Value>) {
    if let Some(list) = input.get("todos").and_then(Value::as_array) {
        let done = list.iter().filter(|t| t["status"] == "completed").count();
        d.todos = Some([done as u32, list.len() as u32]);
        let current = list.iter().find(|t| t["status"] == "in_progress");
        d.task_title = current.and_then(|t| shown_title(t["content"].as_str()?));
        return;
    }
    let Some(response) = response else { return };
    let id = input.get("taskId").or_else(|| response.get("task")?.get("id")).and_then(Value::as_str);
    let status = match input.get("taskId") {
        Some(_) => input.get("status").and_then(Value::as_str),
        None => input.get("subject").map(|_| "pending"),
    };
    if let (Some(id), Some(status)) = (id, status.filter(|s| TASK_STATUSES.contains(s))) {
        d.task = clean_short_text(id, 48).map(|id| [id, status.to_string()]);
        d.task_title = input.get("subject").and_then(Value::as_str).and_then(shown_title);
    }
}

const CODE_EXTENSIONS: [&str; 62] = [
    "rs", "ts", "tsx", "js", "jsx", "mjs", "cjs", "mts", "cts", "vue", "svelte", "css", "scss", "less", "html", "wgsl",
    "glsl", "metal", "hlsl", "py", "rb", "go", "java", "kt", "kts", "swift", "m", "mm", "c", "h", "cc", "cpp", "hpp",
    "cs", "php", "dart", "ex", "exs", "erl", "hs", "ml", "scala", "clj", "lua", "r", "jl", "sh", "bash", "zsh", "fish",
    "ps1", "bat", "sql", "graphql", "proto", "toml", "yaml", "yml", "json", "gradle", "cmake", "zig",
];
const PRIVATE_WORDS: [&str; 16] = [
    "secret", "secrets", "credential", "credentials", "password", "passwords", "passwd", "token", "tokens", "key", "keys",
    "apikey", "private", "env", "auth", "oauth",
];

/// The file's name when it may be shown: a code file whose name has no word about secrets.
fn shown_name(path: &str) -> Option<String> {
    let name = path.rsplit(['/', '\\']).next()?;
    let (_, ext) = name.rsplit_once('.')?;
    if !CODE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()) {
        return None;
    }
    // Split at signs and at camelCase humps, so `authToken.ts` is caught and `keyboard.rs` is not.
    let mut words = String::new();
    let mut lower = false;
    for c in name.chars() {
        if c.is_uppercase() && lower {
            words.push(' ');
        }
        lower = c.is_lowercase() || c.is_numeric();
        words.push(if c.is_alphanumeric() { c } else { ' ' });
    }
    let words = words.to_lowercase();
    if words.split(' ').any(|w| PRIVATE_WORDS.contains(&w)) {
        return None;
    }
    clean_short_text(name, 28)
}

/// A task's name, unless it holds something that looks like a path, an address, a setting's value or a key.
fn shown_title(title: &str) -> Option<String> {
    let private = |w: &str| {
        w.contains(['@', '\\', '=']) || w.contains("://") || w.trim_start_matches(['`', '"', '\'', '(']).starts_with(['/', '~'])
            || w.matches('/').count() > 1
            || (w.len() >= 20 && w.is_ascii() && w.contains(|c: char| c.is_ascii_digit()))
    };
    if title.split_whitespace().any(private) {
        return None;
    }
    clean_short_text(title, 36)
}

fn path_key(path: &str) -> String {
    let mut h = DefaultHasher::new();
    path.hash(&mut h);
    format!("{:x}", h.finish())
}

/// Lines added and removed, from the patch Claude Code sends with an edit; a new file has only its content.
fn changed_lines(response: &Value) -> (u32, u32) {
    if response["type"] == "create" {
        return (response["content"].as_str().map_or(0, |c| c.lines().count()) as u32, 0);
    }
    let hunks = response["structuredPatch"].as_array().map(Vec::as_slice).unwrap_or_default();
    let lines = || hunks.iter().filter_map(|h| h["lines"].as_array()).flatten().filter_map(Value::as_str);
    (lines().filter(|l| l.starts_with('+')).count() as u32, lines().filter(|l| l.starts_with('-')).count() as u32)
}

fn command_text(input: &Value) -> String {
    match input.get("command").or_else(|| input.get("cmd")) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Array(words)) => words.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" "),
        _ => String::new(),
    }
}

fn output_text(response: &Value) -> String {
    let part = |key: &str| response.get(key).and_then(Value::as_str).unwrap_or("");
    match response {
        Value::String(s) => s.clone(),
        _ => format!("{}\n{}", part("stdout"), part("stderr")),
    }
}

/// The counts in a test run's own summary lines. A run that prints several (cargo, one per binary) is added up.
fn count_tests(output: &str) -> Vec<TestCount> {
    let mut found: Vec<TestCount> = Vec::new();
    for line in strip_ansi(output).lines() {
        let Some((runner, passed, failed)) = summary_line(line.trim()) else { continue };
        match found.iter_mut().find(|c| c.runner == runner) {
            Some(c) => {
                c.passed = c.passed.saturating_add(passed);
                c.failed = c.failed.saturating_add(failed);
            }
            None => found.push(TestCount { runner: runner.to_string(), passed, failed }),
        }
    }
    found
}

fn summary_line(line: &str) -> Option<(&'static str, u32, u32)> {
    // node --test: `ℹ pass 2`, or `# pass 2` in TAP.
    if let Some(rest) = line.strip_prefix("ℹ ").or_else(|| line.strip_prefix("# ")) {
        return match rest.split_once(' ')? {
            ("pass", n) => Some(("node", n.parse().ok()?, 0)),
            ("fail", n) => Some(("node", 0, n.parse().ok()?)),
            _ => None,
        };
    }
    let bare = line.trim_matches(['=', ' ']);
    let runner = if line.starts_with("test result:") {
        "cargo"
    } else if line.starts_with("Summary") && line.contains(" run:") {
        "nextest"
    } else if line.starts_with("Tests:") || line.starts_with("Tests ") {
        "js" // Jest and Vitest
    } else if bare.contains(" in ") && bare.starts_with(|c: char| c.is_ascii_digit()) && bare.ends_with(['s', ')']) {
        "pytest"
    } else {
        return None;
    };
    let words: Vec<&str> = bare.split_whitespace().map(|w| w.trim_matches([',', ';', '.', '|', '(', ')'])).collect();
    let before = |names: &[&str]| words.windows(2).find(|w| names.contains(&w[1])).and_then(|w| w[0].parse::<u32>().ok());
    let (passed, failed) = (before(&["passed"]), before(&["failed"]));
    let errors = if runner == "pytest" { before(&["error", "errors"]) } else { None };
    passed.or(failed).or(errors)?;
    Some((runner, passed.unwrap_or(0), failed.unwrap_or(0).saturating_add(errors.unwrap_or(0))))
}

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            out.push(c);
        } else if chars.next() == Some('[') {
            chars.by_ref().find(|c| c.is_ascii_alphabetic());
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn of(raw: Value) -> AgentDetails {
        details_from_payload(&raw).unwrap_or_default()
    }

    fn bash(command: &str, stdout: &str) -> AgentDetails {
        of(json!({ "tool_name": "Bash", "tool_input": { "command": command }, "tool_response": { "stdout": stdout, "stderr": "" } }))
    }

    fn counts(stdout: &str) -> Vec<(String, u32, u32)> {
        count_tests(stdout).into_iter().map(|c| (c.runner, c.passed, c.failed)).collect()
    }

    #[test]
    fn an_edit_counts_its_lines_and_a_new_file_its_content() {
        let d = of(json!({ "tool_name": "Edit", "tool_input": { "file_path": "/Users/me/acme/src/agentText.ts" }, "tool_response": {
            "structuredPatch": [{ "lines": [" one", "-two", "+TWO", "+two and a half", " three"] }, { "lines": ["-x"] }] } }));
        assert_eq!(d.file.as_deref(), Some("agentText.ts"));
        assert_eq!(d.edit.as_ref().map(|e| (e.added, e.removed)), Some((2, 2)));
        assert!(!serde_json::to_string(&d).unwrap().contains("acme"), "no path leaves");
        let d = of(json!({ "tool_name": "Write", "tool_input": { "file_path": "/p/b.txt" },
            "tool_response": { "type": "create", "content": "alpha\nbeta\ngamma\n", "structuredPatch": [] } }));
        assert_eq!((d.file, d.edit.map(|e| (e.added, e.removed))), (None, Some((3, 0))));
        // Before the call there is only the name; reading changes nothing.
        assert_eq!(of(json!({ "tool_name": "Edit", "tool_input": { "file_path": "/p/a.rs" } })).edit, None);
        assert_eq!(of(json!({ "tool_name": "Read", "tool_input": { "file_path": "/p/a.rs" }, "tool_response": {} })).edit, None);
    }

    #[test]
    fn only_harmless_code_file_names_are_shown() {
        for shown in ["keyboard.rs", "hotkeys.ts", "C:\\w\\tokenizer.py", "package.json", "/a/b/mod.rs"] {
            assert!(shown_name(shown).is_some(), "{shown}");
        }
        for hidden in [".env", ".env.json", "credentials.json", "authToken.ts", "api_key.py", "id_rsa", "server.pem", "Q3 layoffs.docx",
            "notes.md", "clients.csv", "my-secret.yaml", "/secret/dir/"] {
            assert_eq!(shown_name(hidden), None, "{hidden}");
        }
    }

    #[test]
    fn a_command_gives_its_kind_and_listed_name_only() {
        let d = bash("curl -H 'Authorization: Bearer abc123' https://x.test && cargo test --token=x", "");
        assert_eq!(serde_json::to_value(&d).unwrap(), json!({ "work": "test", "command": "cargo test", "tests": [] }));
        assert_eq!(details_from_payload(&json!({ "tool_name": "Bash", "tool_input": { "command": "./deploy-abc.sh hunter2", "description": "Print the password" } })), None);
    }

    #[test]
    fn each_runner_summary_is_read() {
        let one = |r: &str, p, f| vec![(r.to_string(), p, f)];
        assert_eq!(counts("✔ a (0.2ms)\nℹ tests 2\nℹ suites 0\nℹ pass 1\nℹ fail 1\nℹ cancelled 0"), one("node", 1, 1));
        assert_eq!(counts("# tests 3\n# pass 3\n# fail 0"), one("node", 3, 0));
        assert_eq!(counts("test result: ok. 12 passed; 0 failed; 1 ignored; 0 measured\n\ntest result: FAILED. 3 passed; 2 failed; 0 ignored"), one("cargo", 15, 2));
        assert_eq!(counts("     Summary [   1.2s] 10 tests run: 9 passed, 1 failed, 0 skipped"), one("nextest", 9, 1));
        assert_eq!(counts("\u{1b}[2m Test Files \u{1b}[22m 1 failed | 3 passed (4)\n\u{1b}[2m      Tests \u{1b}[22m \u{1b}[31m2 failed\u{1b}[39m | \u{1b}[32m126 passed\u{1b}[39m (128)"), one("js", 126, 2));
        assert_eq!(counts("Test Suites: 1 passed, 1 total\nTests:       1 failed, 126 passed, 127 total"), one("js", 126, 1));
        assert_eq!(counts("===== 1 failed, 126 passed, 2 warnings, 1 error in 1.23s ====="), one("pytest", 126, 2));
        assert_eq!(counts("126 passed in 0.12s"), one("pytest", 126, 0));
        assert_eq!(counts("3 files changed in src\nTests are fun\n# pass me the salt\nrunning 4 tests"), vec![]);
    }

    #[test]
    fn a_cut_or_failed_test_run_does_not_look_like_a_pass() {
        assert_eq!(bash("node --test bad.mjs | tail -2", "  diff: 'simple'\n  }").tests, Some(vec![]));
        let d = of(json!({ "tool_name": "Bash", "tool_input": { "command": "node --test bad.mjs" }, "error": "Exit code 1\nℹ pass 1\nℹ fail 1" }));
        assert_eq!(d.tests.unwrap()[0], TestCount { runner: "node".into(), passed: 1, failed: 1 });
        // Not a test command: what it prints is not a result.
        assert_eq!(bash("cat old.log", "test result: ok. 12 passed; 0 failed").tests, None);
        // Before the call nothing has run.
        assert_eq!(of(json!({ "tool_name": "Bash", "tool_input": { "command": "cargo test" } })).tests, None);
    }

    #[test]
    fn the_task_list_gives_the_progress() {
        let d = of(json!({ "tool_name": "TodoWrite", "tool_input": { "todos": [{ "status": "completed", "content": "x" }, { "status": "pending" }] } }));
        assert_eq!(d.todos, Some([1, 2]));
        assert_eq!(d.task_title, None);
        let d = of(json!({ "tool_name": "TodoWrite", "tool_input": { "todos": [{ "status": "completed", "content": "x" }, { "status": "in_progress", "content": "Write the test" }] } }));
        assert_eq!(d.task_title.as_deref(), Some("Write the test"));
        let task = |raw: Value| of(raw).task;
        let pair = |a: &str, b: &str| Some([a.to_string(), b.to_string()]);
        assert_eq!(task(json!({ "tool_name": "TaskCreate", "tool_input": { "subject": "Read" }, "tool_response": { "task": { "id": "1", "subject": "Read" } } })), pair("1", "pending"));
        assert_eq!(task(json!({ "tool_name": "TaskUpdate", "tool_input": { "taskId": "1", "status": "completed" }, "tool_response": { "success": true } })), pair("1", "completed"));
        assert_eq!(task(json!({ "tool_name": "TaskUpdate", "tool_input": { "taskId": "1", "owner": "x" }, "tool_response": {} })), None);
        assert_eq!(task(json!({ "agent_id": "a1", "tool_name": "TaskUpdate", "tool_input": { "taskId": "1", "status": "completed" }, "tool_response": {} })), None);
    }

    #[test]
    fn a_task_name_is_short_and_holds_no_path_address_or_key() {
        let title = |s: &str| of(json!({ "tool_name": "TaskCreate", "tool_input": { "subject": s, "description": "not shown" }, "tool_response": { "task": { "id": "1" } } })).task_title;
        for s in ["Fix the expired token", "Viết test cho màn đăng nhập", "Add an on/off switch"] {
            assert_eq!(title(s).as_deref(), Some(s));
        }
        assert_eq!(title(&"word ".repeat(20)).unwrap().chars().count(), 36);
        for s in ["Read /etc/hosts", "Edit `~/.zshrc`", "Open src/agents/a.ts", "Mail me@example.com", "Call https://example.com", "Set PASSWORD=hunter2",
            "Use sk-test-0123456789abcdef", r"Open C:\Users\me"] {
            assert_eq!(title(s), None, "{s}");
        }
    }

    #[test]
    fn details_from_another_process_follow_the_same_rules() {
        let d: AgentDetails = serde_json::from_value(json!({ "file": "/Users/me/secret.ts", "work": "rm -rf", "command": "git push my-secret", "task": ["1", "hacked"], "taskTitle": "Read /etc/hosts",
            "edit": { "key": "0123456789abcdef0", "added": 1, "removed": 1 }, "tests": [{ "runner": "my text", "passed": 1, "failed": 0 }] })).unwrap();
        assert_eq!(clean_details(d), Some(AgentDetails { tests: Some(vec![]), ..Default::default() }));
        let good = of(json!({ "tool_name": "Edit", "tool_input": { "file_path": "/p/a.rs" }, "tool_response": {} }));
        assert_eq!(clean_details(good.clone()), Some(good));
    }
}
