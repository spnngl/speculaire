//! The examples of the user docs, run through `speculaire check-config --no-node` (D30, D142), the CLI table of
//! `docs/compatibility.md`, read against the help clap prints (D259), and the tables of `docs/support.md`, read
//! against the `justfile`'s pins and the agent's runtime floors (D266).
#![expect(
    clippy::unwrap_used,
    reason = "the helpers of a test fail it by panicking"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;

/// A fenced block of a Markdown file: its info string (`toml`, `yaml`, `text`) and its text.
struct Block {
    info: String,
    text: String,
}

/// The text of `doc`, a path from the repository's root.
fn read(doc: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(doc);
    std::fs::read_to_string(&path).unwrap()
}

/// The text of the `## ` section of `doc` named `heading`, up to the next one.
fn section<'a>(doc: &'a str, heading: &str) -> Option<&'a str> {
    doc.split("\n## ").find(|s| {
        s.strip_prefix(heading)
            .is_some_and(|rest| rest.starts_with('\n'))
    })
}

/// The rows of the tables in `section`, each a list of its trimmed cells; the header and delimiter rows are left out.
fn rows(section: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    // The rank of the line in its table: the header is 1, the delimiter 2.
    let mut rank = 0;
    for line in section.lines() {
        let Some(row) = line.strip_prefix('|') else {
            rank = 0;
            continue;
        };
        rank += 1;
        if rank <= 2 {
            continue;
        }
        rows.push(
            row.trim_end_matches('|')
                .split('|')
                .map(|cell| cell.trim().to_owned())
                .collect(),
        );
    }
    rows
}

/// The major and minor of `version`, such as `2.3` or `1.35.8`.
fn minor(version: &str) -> (u32, u32) {
    let mut parts = version.split('.').map(|part| part.parse().unwrap());
    (parts.next().unwrap(), parts.next().unwrap())
}

/// The minors the `justfile` pins a release of, by the pin's name: `containerd_2_3 := "2.3.8"` is 2.3 for
/// `containerd_`. Each pin is a release of the minor its name says, which Renovate keeps (D63).
fn pinned(prefix: &str) -> BTreeSet<(u32, u32)> {
    read("justfile")
        .lines()
        .filter_map(|line| {
            let (name, value) = line.split_once(" := ")?;
            let named = minor(&name.strip_prefix(prefix)?.replace('_', "."));
            let release = value.trim_matches('"').trim_start_matches('v');
            let release = release.split('@').next().unwrap();
            assert_eq!(minor(release), named, "{line}: a pin of another minor");
            Some(named)
        })
        .collect()
}

/// The fenced blocks of `doc`, a path from the repository's root, in order.
fn blocks(doc: &str) -> Vec<Block> {
    let markdown = read(doc);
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

/// A subcommand's flags, `--` included, and its arguments, by subcommand.
type Surface = BTreeMap<String, BTreeSet<String>>;

#[test]
fn the_cli_table_names_every_subcommand_flag_and_argument_clap_has() {
    let doc = read("docs/compatibility.md");
    let section = section(&doc, "CLI").expect("docs/compatibility.md has a CLI section");
    let mut table = Surface::new();
    for row in section.lines().filter(|l| l.starts_with("| `")) {
        // `\|` is a pipe inside a cell.
        let row = row.replace(r"\|", "/");
        let cells: Vec<&str> = row.split('|').map(str::trim).collect();
        let [_, name, flags, arguments, ..] = cells[..] else {
            panic!("a row of four cells: {row}");
        };
        let names = flags
            .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .filter(|word| word.starts_with("--"))
            .chain(
                arguments
                    .split(['`', '[', ']', '<', '>', ','])
                    .map(str::trim)
                    .filter(|word| !word.is_empty()),
            )
            .map(str::to_owned)
            .collect();
        let previous = table.insert(name.trim_matches('`').to_owned(), names);
        assert!(previous.is_none(), "a second row for {name}");
    }
    let mut clap = Surface::new();
    for command in section_of(&help(&[]), "Commands:") {
        if command != "help" {
            let usage = help(&[command.as_str()]);
            let mut names = section_of(&usage, "Options:");
            names.retain(|name| name != "--help");
            names.extend(section_of(&usage, "Arguments:").iter().map(|argument| {
                argument
                    .trim_matches(['[', ']', '<', '>', '.'])
                    .to_lowercase()
            }));
            clap.insert(command, names.into_iter().collect());
        }
    }
    assert_eq!(table, clap, "docs/compatibility.md § CLI against clap");
}

/// Each runtime minor the table names has its pin, and the oldest is the floor the agent refuses below (D86).
#[test]
fn the_runtime_table_names_the_minors_the_justfile_pins_from_the_agents_floor() {
    let doc = read("docs/support.md");
    let rows = rows(section(&doc, "Runtimes").expect("docs/support.md has a Runtimes section"));
    let mut runtimes = 0;
    for (runtime, pin, floor) in [
        (
            "containerd",
            "containerd_",
            speculaire_runtime::containerd::MINIMUM,
        ),
        ("CRI-O", "crio_", speculaire_runtime::crio::MINIMUM),
    ] {
        let minors: BTreeSet<(u32, u32)> = rows
            .iter()
            .filter(|row| row[0] == runtime)
            .map(|row| minor(&row[1]))
            .collect();
        runtimes += minors.len();
        assert_eq!(
            minors,
            pinned(pin),
            "docs/support.md § Runtimes, {runtime}, against the justfile"
        );
        assert_eq!(
            minors.first(),
            Some(&minor(&floor.to_string())),
            "the oldest {runtime} of docs/support.md against the agent's floor"
        );
    }
    assert_eq!(runtimes, rows.len(), "a row of another runtime: {rows:?}");
}

#[test]
fn the_kubernetes_table_names_the_minors_the_justfile_pins_a_node_image_of() {
    let doc = read("docs/support.md");
    let minors: BTreeSet<(u32, u32)> =
        rows(section(&doc, "Kubernetes").expect("docs/support.md has a Kubernetes section"))
            .iter()
            .map(|row| minor(&row[0]))
            .collect();
    assert_eq!(
        minors,
        pinned("node_"),
        "docs/support.md § Kubernetes against the justfile"
    );
}

/// `speculaire <args> -h`: the help clap prints from its command tree, hidden subcommands left out.
fn help(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_speculaire"))
        .args(args)
        .arg("-h")
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}: {}", out.status);
    String::from_utf8(out.stdout).unwrap()
}

/// The name each entry of a section of clap's help starts with: a subcommand, a positional argument, or an option's
/// long flag. A line indented further continues the entry above.
fn section_of(help: &str, heading: &str) -> Vec<String> {
    help.lines()
        .skip_while(|line| *line != heading)
        .skip(1)
        .take_while(|line| !line.is_empty())
        .filter_map(|line| {
            let entry = line.trim_start();
            if line.len() - entry.len() > 6 {
                return None;
            }
            entry
                .split([' ', ','])
                .filter(|word| !word.is_empty())
                // An option's short flag, `-h`, comes before its long one.
                .find(|word| word.starts_with("--") || !word.starts_with('-'))
                .map(str::to_owned)
        })
        .collect()
}
