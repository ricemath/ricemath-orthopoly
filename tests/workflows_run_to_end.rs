//! Workflow contracts: each tool a job calls is installed, each `$LIB_` name is defined.
use std::fs;
use std::path::{Path, PathBuf};

/// The workflow folder, or None (with a message) when this tree has no `.github/`.
fn workflow_dir() -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        println!("no .github/workflows here (unpacked crate): test skipped");
        None
    }
}

/// Split a workflow into (job name, steps); a step is the text of one `- ` item at six spaces.
fn jobs(text: &str) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
        } else if in_jobs {
            if !line.starts_with(' ') && !line.is_empty() {
                in_jobs = false;
            } else if line.starts_with("  ")
                && !line.starts_with("   ")
                && line.trim_end().ends_with(':')
            {
                out.push((
                    line.trim().trim_end_matches(':').to_string(),
                    vec![String::new()],
                ));
            } else if let Some(job) = out.last_mut() {
                if line.starts_with("      - ") {
                    job.1.push(String::new());
                }
                let step = job.1.last_mut().unwrap();
                step.push_str(line);
                step.push('\n');
            }
        }
    }
    out
}

fn defined_lib_names(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix("LIB_"))
        .filter_map(|l| l.split_once(':').map(|(n, _)| format!("LIB_{n}")))
        .collect()
}

fn lib_uses(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_');
        if word_start && bytes[i..i + 4] == ['L', 'I', 'B', '_'] {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j] == '_' || bytes[j].is_ascii_digit())
            {
                j += 1;
            }
            found.push(bytes[i..j].iter().collect());
            i = j;
        } else {
            i += 1;
        }
    }
    found
}

/// Problems of one workflow text, as messages.
fn problems(file: &str, text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    let defined = defined_lib_names(text);
    for name in lib_uses(text) {
        if !defined.contains(&name) {
            bad.push(format!("{file}: {name} is used and not defined"));
        }
    }
    for (job, steps) in jobs(text) {
        let installs =
            |idx: usize, pred: &dyn Fn(&str) -> bool| steps[..idx].iter().any(|s| pred(s));
        for (idx, step) in steps.iter().enumerate() {
            let code: String = step
                .lines()
                .filter(|l| !l.trim_start().starts_with('#') && !l.contains("name:"))
                .collect::<Vec<_>>()
                .join("\n");
            let calls = |tool: &str| {
                code.lines().any(|l| {
                    let l = l.trim_start();
                    let l = l.strip_prefix("- ").unwrap_or(l);
                    let l = l.strip_prefix("run:").unwrap_or(l).trim_start();
                    l.starts_with(&format!("{tool} ")) || l.contains(&format!("&& {tool} "))
                })
            };
            if calls("cpanm") {
                let ok = installs(idx, &|s| s.contains("install -y cpanminus"))
                    && installs(idx, &|s| {
                        s.contains("PERL5LIB=") && s.contains("GITHUB_ENV")
                    });
                if !ok {
                    bad.push(format!(
                        "{file}: job {job} calls cpanm with no install step or PERL5LIB"
                    ));
                }
            }
            if code.contains("-m pytest")
                && !installs(idx + 1, &|s| {
                    s.contains("pip install") && s.contains("pytest")
                })
            {
                bad.push(format!("{file}: job {job} runs pytest and installs none"));
            }
            let java = ["javac ", "java ", "mvn "]
                .iter()
                .any(|t| calls(t.trim()) || code.contains(&format!("\"$JAVA_HOME/bin/{}", t)));
            if java && !installs(idx, &|s| s.contains("actions/setup-java@")) {
                bad.push(format!(
                    "{file}: job {job} uses java with no setup-java step"
                ));
            }
        }
    }
    bad
}

#[test]
fn every_workflow_installs_what_it_calls() {
    // Given each workflow, when read, then each called program is installed in its job.
    let Some(dir) = workflow_dir() else { return };
    let mut all = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == "yml") {
            let text = fs::read_to_string(&path).unwrap();
            all.extend(problems(
                &path.file_name().unwrap().to_string_lossy(),
                &text,
            ));
        }
    }
    assert!(all.is_empty(), "{all:#?}");
}

#[test]
fn undefined_lib_name_is_named() {
    // Given a workflow with an undefined LIB_ name, when checked, then it fails and names it.
    let text = "env:\n  LIB_A: 1\njobs:\n  t:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let bad = problems("x.yml", text);
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("LIB_B"));
}

#[test]
fn missing_installs_are_found() {
    // Given jobs with cpanm, pytest or java and no install step, when checked, then each is named.
    let text = "jobs:\n  t:\n    steps:\n      - run: cpanm --notest X\n      - run: python -m pytest -q\n      - run: mvn -B package\n";
    let bad = problems("x.yml", text);
    assert_eq!(bad.len(), 3, "{bad:?}");
}
