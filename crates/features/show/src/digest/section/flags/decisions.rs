//! The ADR departure and ADR check-modification flags.

use std::collections::BTreeSet;
use std::path::Path;

use osq_kernel_specs::{Adr, adr_departures, read_decisions};

use super::tasks::compare_numbers;
use super::{Flag, TaskView};

/// One flag per departure line, then one per task allowed to edit an ADR check.
pub(super) fn flags(
    root: &Path,
    decisions_section: &str,
    tasks: &[TaskView],
    openspec: &str,
) -> Vec<Flag> {
    let records = read_decisions(root, Path::new("decisions"), Path::new(openspec));
    let mut flags = departures(decisions_section);
    flags.extend(checks(&records.adrs, tasks));
    flags
}

/// One `adr_departure` flag per departure line, in section order.
fn departures(section: &str) -> Vec<Flag> {
    adr_departures(section)
        .into_iter()
        .map(|departure| {
            Flag::new(
                "adr_departure",
                format!("departs from ADR {}", departure.number),
                departure.text,
            )
        })
        .collect()
}

/// One `adr_check_modified` flag per task and accepted ADR check it may edit.
fn checks(adrs: &[Adr], tasks: &[TaskView]) -> Vec<Flag> {
    let accepted: Vec<&Adr> = adrs.iter().filter(|adr| adr.status == "accepted").collect();
    let mut ordered: Vec<&TaskView> = tasks.iter().collect();
    ordered.sort_by(|left, right| compare_numbers(&left.number, &right.number));
    let mut flags = Vec::new();
    for task in ordered {
        if !task.tests_modify {
            continue;
        }
        let paths: BTreeSet<&str> = task.paths.iter().map(String::as_str).collect();
        for adr in &accepted {
            for file in &adr.checks {
                if !paths.contains(file.as_str()) {
                    continue;
                }
                flags.push(Flag::new(
                    "adr_check_modified",
                    format!(
                        "task {} may modify a check of ADR {}",
                        task.number, adr.number
                    ),
                    format!(
                        "{file} enforces ADR {}: {} Record it as Departs from ADR {}: in ## Decisions.",
                        adr.number, adr.rule, adr.number
                    ),
                ));
            }
        }
    }
    flags
}
