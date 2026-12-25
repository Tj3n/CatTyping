//! K87: what a shell command is, for the bubble: a test, a build, and its name. The name is put together from the words
//! listed here only, so no argument, path, address or script name of the user's can be in it.

/// Commands that only name a test or a build.
const TALKERS: [&str; 28] = [
    "cd", "cat", "less", "head", "tail", "grep", "rg", "sed", "awk", "find", "ls", "echo", "printf", "git", "gh", "curl", "mkdir",
    "rm", "cp", "mv", "touch", "chmod", "open", "code", "wc", "diff", "which", "pkill",
];
const TEST_WORDS: [&str; 6] = ["vitest", "jest", "pytest", "rspec", "phpunit", "ctest"];
const TEST_PHRASES: [&str; 14] = [
    " cargo test", " cargo nextest", " npm test", " npm run test", " pnpm test", " pnpm run test", " yarn test", " bun test",
    " go test", " swift test", " dotnet test", " mix test", " artisan test", " gradlew test",
];
const BUILD_PHRASES: [&str; 15] = [
    " cargo build", " npm run build", " pnpm build", " pnpm run build", " yarn build", " bun run build", " tauri build",
    " vite build", " next build", " go build", " swift build", " dotnet build", " docker build", " gradlew build", " cmake --build",
];
/// Programs whose name may be shown, each with the words that may follow it.
const NAMES: &[(&str, &str)] = &[
    ("git", "add bisect blame branch checkout cherry-pick clean clone commit diff fetch grep init log ls-files merge mv pull push rebase reflog remote reset restore revert rm show stash status submodule switch tag worktree"),
    ("gh", "api auth browse checks clone comment create diff download edit issue list merge pr release repo review run search upload view watch workflow"),
    ("npm", "audit build ci dev exec install link lint list login outdated pack publish run start test uninstall update version view"),
    ("pnpm", "add audit build dev dlx exec install lint list outdated publish remove run start test update"),
    ("yarn", "add audit build dev install lint publish remove run start test upgrade"),
    ("bun", "add build dev install lint remove run start test update"),
    ("deno", "check fmt lint run task test"),
    ("node", "--test"), ("tsc", ""), ("eslint", ""), ("prettier", ""), ("vite", "build dev preview"), ("next", "build dev lint start"),
    ("tauri", "build dev"),
    ("cargo", "add audit bench build check clean clippy doc fetch fmt install metadata nextest publish run test tree update"),
    ("rustc", ""), ("rustup", "target toolchain update"),
    ("python", ""), ("python3", ""), ("pip", "freeze install list uninstall"), ("pip3", "freeze install list uninstall"),
    ("uv", "add lock pip remove run sync"), ("poetry", "add install lock remove run update"), ("ruff", "check format"), ("mypy", ""), ("black", ""),
    ("go", "build fmt generate get install mod run test vet"),
    ("swift", "build package run test"), ("xcodebuild", "archive build test"), ("xcrun", ""), ("pod", "install update"),
    ("gradlew", "build clean lint test"), ("gradle", "build clean lint test"), ("mvn", "clean compile install package test verify"),
    ("dotnet", "add build publish restore run test"), ("cmake", "--build"), ("make", "all build check clean install lint test"), ("ninja", ""),
    ("composer", "install require update"), ("php", "artisan"), ("bundle", "exec install update"), ("mix", "compile test"),
    ("docker", "build compose down exec images logs ps pull push restart run start stop up"),
    ("kubectl", "apply delete describe get logs rollout"), ("terraform", "apply destroy fmt init plan validate"),
    ("brew", "audit fetch info install list style uninstall update upgrade"), ("apt", "install remove update upgrade"),
    ("curl", ""), ("wget", ""), ("ssh", ""), ("scp", ""), ("rsync", ""), ("psql", ""), ("mysql", ""), ("sqlite3", ""), ("redis-cli", ""),
    ("ls", ""), ("cat", ""), ("head", ""), ("tail", ""), ("grep", ""), ("rg", ""), ("find", ""), ("sed", ""), ("awk", ""), ("jq", ""), ("wc", ""),
    ("diff", ""), ("mkdir", ""), ("cp", ""), ("mv", ""), ("rm", ""), ("touch", ""), ("chmod", ""), ("tar", ""), ("unzip", ""), ("zip", ""),
    ("ps", ""), ("kill", ""), ("pkill", ""), ("lsof", ""), ("du", ""), ("df", ""), ("open", ""),
];
/// Words that take one more: `npm run build`, `gh pr create`.
const GROUPS: [&str; 8] = ["run", "compose", "pr", "issue", "release", "repo", "workflow", "nextest"];
/// Commands that only set the scene for the next one in a chain.
const FILLERS: [&str; 10] = ["cd", "echo", "printf", "export", "set", "source", ".", "sleep", "pwd", "true"];

/// "test" or "build" for a command that runs one, wherever it stands in a chain or a pipe, and the name of that command;
/// else the name of the chain's first real command.
pub(super) fn read_command(command: &str) -> (Option<&'static str>, Option<String>) {
    let command = command.split("<<").next().unwrap_or(""); // what follows is a text, not commands
    let mut build = None;
    let mut first = None;
    for part in command.split(['|', '&', ';', '\n']) {
        let words: Vec<&str> = part
            .trim_start_matches([' ', '('])
            .split_whitespace()
            .skip_while(|w| matches!(*w, "env" | "sudo" | "time" | "exec" | "npx" | "bunx") || (w.contains('=') && !w.starts_with('-')))
            .collect();
        let Some(program) = words.first().map(|w| base(w)) else { continue };
        match kind(&program, &words) {
            Some("test") => return (Some("test"), name_of_work(&program, &words)),
            Some(_) if build.is_none() => build = Some(name_of_work(&program, &words)),
            _ => {}
        }
        if first.is_none() && !FILLERS.contains(&program.as_str()) {
            first = Some(name(&program, &words));
        }
    }
    match build {
        Some(name) => (Some("build"), name),
        None => (None, first.flatten()),
    }
}

fn base(word: &str) -> String {
    word.rsplit('/').next().unwrap_or("").to_ascii_lowercase()
}

fn kind(program: &str, words: &[&str]) -> Option<&'static str> {
    if TALKERS.contains(&program) {
        return None;
    }
    let line = format!(" {}", words.join(" ").to_ascii_lowercase());
    let script = |w: &&str| {
        let name = base(w);
        name.starts_with("test") && [".sh", ".mjs", ".js", ".py"].iter().any(|e| name.ends_with(e))
    };
    if words.iter().any(|w| TEST_WORDS.contains(&base(w).as_str()))
        || TEST_PHRASES.iter().any(|p| line.contains(p))
        || words.iter().take(2).any(script)
        || (program == "node" && words.contains(&"--test"))
        || (program == "xcodebuild" && words.contains(&"test"))
    {
        return Some("test");
    }
    (matches!(program, "make" | "xcodebuild") || BUILD_PHRASES.iter().any(|p| line.contains(p))).then_some("build")
}

/// The listed words only, in their order: `git -C /p commit -m x` is `git commit`.
fn name(program: &str, words: &[&str]) -> Option<String> {
    let (program, follow) = NAMES.iter().find(|(p, _)| *p == program)?;
    let mut name = program.to_string();
    for word in words.iter().skip(1).take(5) {
        if let Some(known) = follow.split(' ').find(|f| !f.is_empty() && f == word) {
            name = format!("{name} {known}");
            if !GROUPS.contains(&known) {
                break;
            }
        }
    }
    Some(name)
}

/// A test's or build's name, when it says more than "Running tests…" does: not for `node` or `npm run`.
fn name_of_work(program: &str, words: &[&str]) -> Option<String> {
    if let Some(runner) = TEST_WORDS.iter().find(|t| words.iter().any(|w| base(w) == **t)) {
        return Some(runner.to_string());
    }
    name(program, words).filter(|n| matches!(n.as_str(), "make" | "xcodebuild") || (n.contains(' ') && !n.ends_with(" run")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_and_builds_are_recognised() {
        for c in ["cargo test -p x", "cd app && npx vitest run a.test.ts | tail -12", "CI=1 npm test", "./scripts/test-rust.sh", "python3 -m pytest -q",
            "node --test scripts/*.mjs", "npm run test:unit", "xcodebuild -scheme A test"] {
            assert_eq!(read_command(c).0, Some("test"), "{c}");
        }
        for c in ["cargo build --release", "npm run build", "make -j8", "npx tauri build --bundles app"] {
            assert_eq!(read_command(c).0, Some("build"), "{c}");
        }
        for c in ["mkdir tests", "git commit -m 'run cargo test'", "cat jest.config.js", "ls", "cat > a <<EOF\ncargo test\nEOF", ""] {
            assert_eq!(read_command(c).0, None, "{c}");
        }
    }

    #[test]
    fn a_name_has_only_listed_words() {
        for (c, n) in [
            ("git commit -m \"Fix ABC login\"", "git commit"),
            ("cd /Users/me/abc && git -C /p push origin abc-branch", "git push"),
            ("npm install three", "npm install"),
            ("npm run build && git push", "npm run build"),
            ("npm run abc-deploy", "npm run"),
            ("gh pr create --title 'ABC'", "gh pr create"),
            ("curl -H 'Authorization: Bearer abc' https://abc.test", "curl"),
            ("psql postgres://admin:pass@db/abc", "psql"),
            ("PGPASSWORD=x /usr/local/bin/psql abc", "psql"),
            ("cargo test abc::", "cargo test"),
            ("git add -A && cargo test abc", "cargo test"),
            ("npx vitest run abc.test.ts", "vitest"),
            ("python3 -m pytest -q", "pytest"),
            ("make -j8", "make"),
        ] {
            assert_eq!(read_command(c).1.as_deref(), Some(n), "{c}");
            assert_eq!(read_command(n).1.as_deref(), Some(n), "a name reads as itself");
        }
        for c in ["./deploy-abc.sh prod", "./deploy-abc.sh && git push", "for f in *; do rm $f; done", "npm run test:abc", "./scripts/test-abc.sh", "echo hunter2", ""] {
            assert_eq!(read_command(c).1, None, "{c}");
        }
    }
}
