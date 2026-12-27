use std::cell::RefCell;
use std::fs;
use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use anyhow::Result;
use async_trait::async_trait;
use ignore::WalkBuilder;
use regex::bytes::RegexBuilder;
use serde_json::json;

use crate::fs_tools::{
    ancestor_ignore_capabilities, dir_prefix, is_valid_walk_file, resolve_path, strip_dir_prefix,
};
use crate::types::{Tool, ToolContext, ToolOutput};
use corex_core::safe_truncate_str;

/// Partial hits are returned with a notice once this expires.
const GREP_TIMEOUT: Duration = Duration::from_secs(15);
/// Per-file cap so one generated file cannot use up the match budget.
const GREP_MAX_MATCHES_PER_FILE: usize = 25;

thread_local! {
    static READ_BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

pub struct GrepTool;

#[async_trait]
impl Tool for GrepTool {
    fn name(&self) -> &'static str {
        "grep_search"
    }

    fn needs_confirmation(&self, args: &serde_json::Value, context: &ToolContext) -> bool {
        crate::fs_tools::read_path_needs_confirmation(
            self.name(),
            crate::fs_tools::dir_path_arg(args),
            context,
        )
    }

    fn description(&self) -> &'static str {
        "Searches for a regular expression pattern within file contents. [PREFERRED for searching text in files — use this instead of run_shell_command with grep]"
    }

    fn parameters(&self) -> serde_json::Value {
        json!({
            "type": "object",
            "properties": {
                "pattern": {
                    "type": "string",
                    "description": "The regular expression (regex) pattern to search for within file contents."
                },
                "dir_path": {
                    "type": "string",
                    "description": "Optional: Directory or file to search within. Defaults to current workspace root if omitted."
                },
                "include_pattern": {
                    "type": "string",
                    "description": "Optional: Glob pattern to filter files (e.g. '*.rs', 'src/**')."
                },
                "case_sensitive": {
                    "type": "boolean",
                    "description": "Optional: If true, search is case-sensitive. Defaults to false."
                },
                "context": {
                    "type": "integer",
                    "description": "Optional: Lines of context around each match (default 1)."
                },
                "total_max_matches": {
                    "type": "integer",
                    "description": "Optional: Maximum total matching lines to return (default 50)."
                }
            },
            "required": ["pattern"]
        })
    }

    async fn execute(&self, args: serde_json::Value, context: &ToolContext) -> Result<ToolOutput> {
        let pattern_str = args
            .get("pattern")
            .or_else(|| args.get("query"))
            .and_then(|v| v.as_str());

        let pattern = match pattern_str {
            Some(p) => p,
            None => return Ok(ToolOutput::error("Missing 'pattern' argument.")),
        };

        let case_sensitive = args.get("case_sensitive").and_then(|v| v.as_bool()).unwrap_or(false);
        let context_lines = args.get("context").and_then(|v| v.as_u64()).unwrap_or(1) as usize;
        let max_matches = args
            .get("total_max_matches")
            .or_else(|| args.get("max_matches"))
            .and_then(|v| v.as_u64())
            .unwrap_or(50) as usize;

        let root_dir = crate::fs_tools::dir_path_arg(&args)
            .map(|p| resolve_path(&context.workspace_dir, p))
            .unwrap_or_else(|| context.workspace_dir.clone());

        if crate::fs_tools::is_sensitive_system_path(&root_dir) {
            return Ok(ToolOutput::error(format!(
                "Access denied: searching sensitive credential directory '{}' is forbidden.",
                root_dir.display()
            )));
        }

        let include_filter = args
            .get("include_pattern")
            .and_then(|v| v.as_str())
            .and_then(|pat| globset::Glob::new(pat).ok().map(|g| g.compile_matcher()));

        let regex = match RegexBuilder::new(pattern)
            .case_insensitive(!case_sensitive)
            .build()
        {
            Ok(r) => r,
            Err(e) => return Ok(ToolOutput::error(format!("Invalid regex pattern: {}", e))),
        };

        let pattern_owned = pattern.to_string();
        let workspace_dir = context.workspace_dir.clone();
        let workspace_prefix = dir_prefix(&workspace_dir);
        let output = tokio::task::spawn_blocking(move || {
            let num_threads = std::thread::available_parallelism()
                .map(|n| n.get().min(12))
                .unwrap_or(4);
            let started = Instant::now();
            let timed_out = AtomicBool::new(false);
            let total_matches_atomic = std::sync::atomic::AtomicUsize::new(0);
            let file_results: std::sync::Mutex<Vec<(String, Vec<(usize, Vec<String>)>)>> =
                std::sync::Mutex::new(Vec::new());
            let (ancestor_rules, in_vcs_repo) = ancestor_ignore_capabilities(&root_dir);

            let walker = WalkBuilder::new(&root_dir)
                .hidden(false)
                .git_ignore(true)
                // Apply .gitignore outside git repositories too.
                .require_git(false)
                // `.parents(true)` allocates per entry; pay it only when ancestors have rules.
                .parents(ancestor_rules)
                .git_global(in_vcs_repo)
                .git_exclude(in_vcs_repo)
                .threads(num_threads)
                .filter_entry(|entry| entry.file_name() != std::ffi::OsStr::new(".git"))
                .build_parallel();

            walker.run(|| {
                let regex = &regex;
                let include_filter = &include_filter;
                let root_dir = &root_dir;
                let workspace_dir = &workspace_dir;
                let workspace_prefix = &workspace_prefix;
                let started = &started;
                let timed_out = &timed_out;
                let total_matches_atomic = &total_matches_atomic;
                let file_results = &file_results;
                Box::new(move |entry_res| {
                    if total_matches_atomic.load(Ordering::Relaxed) >= max_matches {
                        return ignore::WalkState::Quit;
                    }
                    if started.elapsed() >= GREP_TIMEOUT {
                        timed_out.store(true, Ordering::Relaxed);
                        return ignore::WalkState::Quit;
                    }
                    let Ok(entry) = entry_res else {
                        return ignore::WalkState::Continue;
                    };
                    if !is_valid_walk_file(&entry, root_dir) {
                        return ignore::WalkState::Continue;
                    }
                    let path = entry.path();
                    let path_str = path.to_string_lossy();
                    let rel_display =
                        strip_dir_prefix(path, &path_str, workspace_dir, workspace_prefix);

                    if let Some(ref filter) = include_filter {
                        let file_name = entry.file_name().to_string_lossy();
                        if !filter.is_match(rel_display.as_ref()) && !filter.is_match(file_name.as_ref()) {
                            return ignore::WalkState::Continue;
                        }
                    }

                    READ_BUF.with(|cell| {
                        let mut buf = cell.borrow_mut();
                        buf.clear();
                        let mut file = match fs::File::open(path) {
                            Ok(f) => f,
                            Err(_) => return ignore::WalkState::Continue,
                        };
                        // Cap the read at 10 MB + 1 instead of a separate fstat per file.
                        const MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;
                        if file.by_ref().take(MAX_FILE_BYTES + 1).read_to_end(&mut buf).is_err() {
                            return ignore::WalkState::Continue;
                        }
                        if buf.len() as u64 > MAX_FILE_BYTES {
                            return ignore::WalkState::Continue;
                        }
                        if buf[..buf.len().min(1024)].contains(&0) {
                            return ignore::WalkState::Continue;
                        }
                        // Raw-byte search skips UTF-8 validation of the whole tree; only matching
                        // lines get decoded for display.
                        if !regex.is_match(&buf) {
                            return ignore::WalkState::Continue;
                        }

                        let per_file = GREP_MAX_MATCHES_PER_FILE.min(max_matches.max(1));
                        let mut lines: Vec<&[u8]> = buf
                            .split(|&b| b == b'\n')
                            .map(|l| l.strip_suffix(b"\r").unwrap_or(l))
                            .collect();
                        if buf.is_empty() {
                            lines.clear();
                        } else if buf.ends_with(b"\n") {
                            lines.pop();
                        }
                        let mut snippets: Vec<(usize, Vec<String>)> = Vec::new();
                        let mut capped_here = false;
                        for (idx, line) in lines.iter().enumerate() {
                            if regex.is_match(line) {
                                let start = idx.saturating_sub(context_lines);
                                let end = (idx + context_lines + 1).min(lines.len());
                                let mut block = Vec::with_capacity(end - start + 2);
                                block.push(format!("--- {} ---", rel_display));
                                for (i, l) in lines[start..end].iter().enumerate() {
                                    let line_num = start + i + 1;
                                    let marker = if line_num == idx + 1 { ">" } else { " " };
                                    let text = String::from_utf8_lossy(l);
                                    let display_line = if text.len() > 350 {
                                        format!("{}... [truncated]", safe_truncate_str(&text, 350))
                                    } else {
                                        text.into_owned()
                                    };
                                    block.push(format!("{}{:4} | {}", marker, line_num, display_line));
                                }
                                block.push(String::new());
                                snippets.push((idx, block));

                                let prev = total_matches_atomic.fetch_add(1, Ordering::Relaxed);
                                if prev + 1 >= max_matches {
                                    break;
                                }
                                if snippets.len() >= per_file {
                                    capped_here = true;
                                    break;
                                }
                            }
                        }
                        if capped_here {
                            if let Some((_, block)) = snippets.last_mut() {
                                block.push(format!(
                                    "... [per-file cap {} reached; more matches may exist in {}]",
                                    per_file, rel_display
                                ));
                                block.push(String::new());
                            }
                        }

                        if !snippets.is_empty() {
                            if let Ok(mut guard) = file_results.lock() {
                                guard.push((rel_display.to_string(), snippets));
                            }
                        }

                        if total_matches_atomic.load(Ordering::Relaxed) >= max_matches {
                            ignore::WalkState::Quit
                        } else {
                            ignore::WalkState::Continue
                        }
                    })
                })
            });

            let mut collected = file_results.into_inner().unwrap_or_default();
            collected.sort_by(|a, b| a.0.cmp(&b.0));

            let mut output = Vec::new();
            let mut total_matches = 0;
            'outer: for (_, snippets) in collected {
                for (_, block) in snippets {
                    total_matches += 1;
                    output.extend(block);
                    if total_matches >= max_matches {
                        output.push(format!("(Max matches limit {} reached)", max_matches));
                        break 'outer;
                    }
                }
            }
            if timed_out.load(Ordering::Relaxed) {
                output.push(format!(
                    "... [grep_search stopped after {}s: results are partial. Narrow dir_path/include_pattern or use a more specific pattern]",
                    GREP_TIMEOUT.as_secs()
                ));
            }
            output
        })
        .await?;

        if output.is_empty() {
            Ok(ToolOutput::success(format!("No matches found for '{}'.", pattern_owned)))
        } else {
            Ok(ToolOutput::success(output.join("\n")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn grep_searches_directory_and_single_file_and_skips_binaries() {
        let ws = std::env::temp_dir().join(format!("corex_grep_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&ws);
        fs::create_dir_all(ws.join("src")).unwrap();
        fs::write(ws.join("src/main.rs"), "fn alpha() {}\nfn needle_here() {}\n").unwrap();
        fs::write(ws.join("src/ignore.txt"), "nothing\n").unwrap();
        fs::write(ws.join("src/bin.dat"), b"\x00\x01needle_here\x00").unwrap();

        let ctx = ToolContext {
            workspace_dir: ws.clone(),
            yolo_mode: true,
            yolo_all: false,
            sudo_password: None,
            allowed_commands: Vec::new(),
            extra_dirs: Vec::new(),
        };

        let res = GrepTool
            .execute(json!({ "pattern": "needle_here", "include_pattern": "*.rs" }), &ctx)
            .await
            .unwrap();
        assert!(!res.is_error);
        assert!(res.output.contains("src/main.rs"), "{}", res.output);
        assert!(res.output.contains(">   2 | fn needle_here() {}"), "{}", res.output);
        assert!(!res.output.contains("bin.dat"), "{}", res.output);

        // Searching a single file directly via dir_path (depth == 0) must also work.
        let single = GrepTool
            .execute(json!({ "pattern": "needle_here", "dir_path": "src/main.rs" }), &ctx)
            .await
            .unwrap();
        assert!(!single.is_error);
        assert!(single.output.contains("fn needle_here()"), "{}", single.output);

        let _ = fs::remove_dir_all(&ws);
    }

    #[tokio::test]
    async fn grep_respects_gitignore_outside_a_git_repository_and_reads_non_utf8() {
        let ws = std::env::temp_dir().join(format!("corex_grep_ignore_{}", std::process::id()));
        let _ = fs::remove_dir_all(&ws);
        fs::create_dir_all(&ws).unwrap();
        fs::write(ws.join(".gitignore"), "ignored.txt\n").unwrap();
        fs::write(ws.join("ignored.txt"), "needle here\n").unwrap();
        fs::write(ws.join("kept.txt"), "needle here too\n").unwrap();
        fs::write(ws.join("latin1.txt"), b"caf\xe9 needle\n").unwrap();

        let ctx = ToolContext {
            workspace_dir: ws.clone(),
            yolo_mode: true,
            yolo_all: false,
            sudo_password: None,
            allowed_commands: Vec::new(),
            extra_dirs: Vec::new(),
        };

        let res = GrepTool.execute(json!({ "pattern": "needle" }), &ctx).await.unwrap();
        assert!(!res.is_error, "{}", res.output);
        assert!(res.output.contains("kept.txt"), "{}", res.output);
        assert!(res.output.contains("latin1.txt"), "{}", res.output);
        assert!(!res.output.contains("ignored.txt"), "{}", res.output);
        let _ = fs::remove_dir_all(&ws);
    }

    #[tokio::test]
    async fn grep_caps_matches_per_file() {
        let ws = std::env::temp_dir().join(format!("corex_grep_cap_{}", std::process::id()));
        let _ = fs::remove_dir_all(&ws);
        fs::create_dir_all(&ws).unwrap();
        let body: String = (1..=60).map(|i| format!("needle line {i}\n")).collect();
        fs::write(ws.join("many.txt"), body).unwrap();

        let ctx = ToolContext {
            workspace_dir: ws.clone(),
            yolo_mode: true,
            yolo_all: false,
            sudo_password: None,
            allowed_commands: Vec::new(),
            extra_dirs: Vec::new(),
        };

        let res = GrepTool
            .execute(json!({ "pattern": "needle", "total_max_matches": 100 }), &ctx)
            .await
            .unwrap();
        assert!(!res.is_error, "{}", res.output);
        assert!(res.output.contains("per-file cap 25 reached"), "{}", res.output);
        assert_eq!(res.output.matches("--- many.txt ---").count(), 25, "{}", res.output);
        let _ = fs::remove_dir_all(&ws);
    }
}
