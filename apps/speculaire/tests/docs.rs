//! The examples of the user docs, run through `speculaire check-config --no-node` (D30, D142).
#![expect(
    clippy::unwrap_used,
    reason = "the helpers of a test fail it by panicking"
)]

use std::path::Path;
use std::process::Command;

/// A fenced block of a Markdown file: its info string (`toml`, `yaml`, `text`) and its text.
struct Block {
    info: String,
    text: String,
}

/// The fenced blocks of `doc`, a path from the repository's root, in order.
fn blocks(doc: &str) -> Vec<Block> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(doc);
    let markdown = std::fs::read_to_string(&path).unwrap();
    let mut blocks = Vec::new();
    let mut open: Option<Block> = None;
    for line in markdown.lines() {
        match (open.as_mut(), line.strip_prefix("```")) {
            (None, Some(info)) => {
                open = Some(Block {
                    info: info.trim().to_owned(),
                    text: String::new(),
                });
            }
            (Some(_), Some(_)) => blocks.extend(open.take()),
            (Some(block), None) => {
                block.text.push_str(line);
                block.text.push('\n');
            }
            (None, None) => {}
        }
    }
    assert!(open.is_none(), "{doc}: a fenced block is not closed");
    blocks
}

/// `speculaire check-config --no-node` on `config`, written to a file in `dir`: its exit code and stderr.
fn check(dir: &Path, config: &str) -> (Option<i32>, String) {
    let path = dir.join("config.toml");
    std::fs::write(&path, config).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_speculaire"))
        .args(["check-config", "--no-node"])
        .arg(&path)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn every_config_in_the_configuration_guide_passes_check_config() {
    let dir = tempfile::tempdir().unwrap();
    let configs: Vec<Block> = blocks("docs/configuration.md")
        .into_iter()
        .filter(|block| block.info == "toml")
        .collect();
    assert!(configs.len() >= 3, "the guide's three examples are gone");
    for config in configs {
        assert_eq!(
            check(dir.path(), &config.text),
            (Some(0), String::new()),
            "{}",
            config.text
        );
    }
}

/// A `yaml` block is a policy file, which passes; when a `text` block follows it, it fails, and the `text` block is
/// what `check-config` says after the policy file's path.
#[test]
fn every_policy_in_the_policy_guide_passes_check_config_or_fails_as_it_says() {
    let dir = tempfile::tempdir().unwrap();
    let policy = dir.path().join("policy.yaml");
    let config = format!("[verify]\npolicy = \"{}\"\n", policy.display());
    let blocks = blocks("docs/policy.md");
    let mut policies = 0;
    for (n, block) in blocks.iter().enumerate() {
        if block.info != "yaml" {
            continue;
        }
        policies += 1;
        std::fs::write(&policy, &block.text).unwrap();
        let (code, stderr) = check(dir.path(), &config);
        match blocks.get(n + 1).filter(|next| next.info == "text") {
            None => assert_eq!((code, stderr.as_str()), (Some(0), ""), "{}", block.text),
            Some(said) => {
                let said = format!("{}: {}", policy.display(), said.text.trim_end());
                assert_eq!(code, Some(1), "{}", block.text);
                assert!(
                    stderr.contains(&said),
                    "{}\nwants: {said}\nsays: {stderr}",
                    block.text
                );
            }
        }
    }
    assert!(policies >= 4, "the guide's four authority kinds are gone");
}
