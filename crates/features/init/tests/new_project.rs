//! Proves what `init` prepares for a git repository and for opencode.

mod support;

use std::fs;
use std::path::Path;

use osq_core::{AGENTS_BLOCK, Feature, Invocation};
use osq_feature_init::InitFeature;
use osq_kernel_config::load_config;

use support::Scratch;

/// The agent for tasks.
const CODER: &str = ".opencode/agent/osq-coder.md";
/// The agent for plans.
const PLANNER: &str = ".opencode/agent/osq-planner.md";

/// Runs `init` and gives its output.
fn init(root: &Path) -> String {
    InitFeature::new()
        .run(&Invocation::new(root, "init", Vec::new()))
        .expect("init runs")
        .text
}

/// Proves git is on in a repository, and off elsewhere.
///
/// Covers: rust-init/init-in-a-git-repository
#[test]
fn init_in_a_git_repository() {
    let plain = Scratch::new("git-off");
    init(&plain.path);
    let off = load_config(&plain.path).expect("the config reads");
    assert!(!off.vcs.enabled);

    let repository = Scratch::new("git-on");
    fs::create_dir(repository.path.join(".git")).expect("the folder is created");
    init(&repository.path);
    let on = load_config(&repository.path).expect("the config reads");
    assert!(on.vcs.enabled);
    assert_eq!(on.vcs.author.as_deref(), Some("osq <osq@noreply.invalid>"));
    let differs: Vec<String> = fs::read_to_string(repository.path.join("osq.toml"))
        .expect("the config reads")
        .lines()
        .filter(|line| {
            !include_str!("../src/osq.toml")
                .lines()
                .any(|old| old == *line)
        })
        .map(str::to_owned)
        .collect();
    assert_eq!(
        differs,
        [
            "[vcs]",
            "enabled = true",
            "author = \"osq <osq@noreply.invalid>\""
        ]
    );
}

/// Proves both agents are written once opencode builds or plans.
///
/// Covers: rust-init/init-for-opencode
#[test]
fn init_for_opencode() {
    let none = Scratch::new("opencode-none");
    init(&none.path);
    assert!(!none.path.join(".opencode").exists());

    for (name, toml) in [
        ("builds", "[executor]\nharness = \"opencode\"\n"),
        (
            "plans",
            "[planner]\nharness = \"opencode\"\nmodel = \"m\"\n",
        ),
    ] {
        let scratch = Scratch::new(&format!("opencode-{name}"));
        support::write(&scratch.path, "osq.toml", toml);
        let text = init(&scratch.path);
        for path in [CODER, PLANNER] {
            assert!(
                text.contains(&format!("  created  {path}\n")),
                "{name}: {text}"
            );
        }
        let coder = fs::read_to_string(scratch.path.join(CODER)).expect("the agent reads");
        assert!(coder.starts_with("---\ndescription: "), "{name}");
        assert!(coder.contains("    \"git *\": deny\n"), "{name}");
        assert!(
            coder.ends_with(&format!("---\n\n{AGENTS_BLOCK}\n")),
            "{name}"
        );
        let planner = fs::read_to_string(scratch.path.join(PLANNER)).expect("the agent reads");
        assert!(planner.contains("    \"*\": deny\n"), "{name}");
        assert!(planner.contains("    \"osq lint*\": allow\n"), "{name}");
    }
}

/// Proves an agent a person changed keeps its rules.
///
/// Covers: rust-init/init-keeps-an-agent-s-own-rules
#[test]
fn init_keeps_an_agents_own_rules() {
    let scratch = Scratch::new("opencode-kept");
    support::write(
        &scratch.path,
        "osq.toml",
        "[executor]\nharness = \"opencode\"\n",
    );
    support::write(
        &scratch.path,
        CODER,
        "---\nmine: yes\n---\n<!-- OSQ:START -->\nold\n<!-- OSQ:END -->\n",
    );
    support::write(&scratch.path, PLANNER, "My planner.\n");
    let text = init(&scratch.path);
    for path in [CODER, PLANNER] {
        assert!(text.contains(&format!("  exists   {path}\n")), "{text}");
    }
    assert_eq!(
        fs::read_to_string(scratch.path.join(CODER)).expect("the agent reads"),
        format!("---\nmine: yes\n---\n{AGENTS_BLOCK}\n")
    );
    assert_eq!(
        fs::read_to_string(scratch.path.join(PLANNER)).expect("the agent reads"),
        "My planner.\n"
    );
}
