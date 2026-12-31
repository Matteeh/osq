//! Reading one change folder into the plain data the text sections print.

mod dependency;
mod human;
mod next;
pub(crate) mod placeholder;
mod records;
mod steering;

use std::fs;
use std::path::{Path, PathBuf};

use osq_core::{LandMode, StackCircle, TaskStatus};
use osq_kernel_specs::{
    LandField, parse_frontmatter, read_proposal, read_proposal_land, read_task_file,
};
use osq_kernel_storage::{
    ChangeState, Location, StateRecord, archive_tried, parse_result_sections,
};
use osq_kernel_vcs::Awaited;
use yaml_rust2::Yaml;

use crate::facts::{Facts, LandFacts};
use crate::lookup::Found;

pub(crate) use next::NextStep;

/// The status a change shows after its markers are read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpecStatus {
    /// No approval seal.
    Unapproved,
    /// An unmet dependency.
    Blocked,
    /// A dead task or change.
    Dead,
    /// A running task.
    Running,
    /// Waiting for a task.
    Pending,
    /// Every task is done.
    Done,
    /// A regressed task or change.
    Regressed,
}

impl SpecStatus {
    /// The lowercase status text TypeScript prints between brackets.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Unapproved => "unapproved",
            Self::Blocked => "blocked",
            Self::Dead => "dead",
            Self::Running => "running",
            Self::Pending => "pending",
            Self::Done => "done",
            Self::Regressed => "regressed",
        }
    }
}

/// One halt marker's facts and trimmed body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Marker {
    /// The frontmatter's `reason` string, or empty text.
    pub(crate) reason: String,
    /// Whether the frontmatter's `stuck` is the boolean `true`.
    pub(crate) stuck: bool,
    /// Whether the frontmatter's `verification_passed` is the boolean `true`.
    pub(crate) verification_passed: bool,
    /// The trimmed body, when non-empty.
    pub(crate) diagnostic: Option<String>,
}

/// One task file with the marker state the text prints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Task {
    /// The task number, from its file name.
    pub(crate) number: String,
    /// The frontmatter title.
    pub(crate) title: String,
    /// The status the task line prints.
    pub(crate) status: TaskStatus,
    /// The status TypeScript's next-step derivation reads.
    pub(crate) state_status: TaskStatus,
    /// The trimmed verify command, else empty text.
    pub(crate) verify: String,
    /// The scope entries.
    pub(crate) scope: Vec<String>,
    /// The task's entry paths.
    pub(crate) entry: Vec<String>,
    /// The task's skills.
    pub(crate) skills: Vec<String>,
    /// The acceptance lines.
    pub(crate) acceptance: Vec<String>,
    /// The dead marker, when the file exists.
    pub(crate) dead: Option<Marker>,
    /// The regressed marker, when the file exists.
    pub(crate) regressed: Option<Marker>,
    /// Whether the task's done marker exists.
    pub(crate) done: bool,
    /// Whether the task's running marker exists.
    pub(crate) running: bool,
    /// The trimmed result file body, when non-empty.
    pub(crate) result: Option<String>,
    /// The real disclosure names of the result file.
    pub(crate) disclosures: Option<String>,
}

impl Task {
    /// The dead marker's reason, when it is non-empty.
    pub(crate) fn dead_reason(&self) -> Option<&str> {
        self.dead
            .as_ref()
            .map(|marker| marker.reason.as_str())
            .filter(|reason| !reason.is_empty())
    }

    /// The dead marker's trimmed diagnostic, when non-empty.
    pub(crate) fn dead_diagnostic(&self) -> Option<&str> {
        self.dead
            .as_ref()
            .and_then(|marker| marker.diagnostic.as_deref())
    }
}

/// The land mode and try text the header prints.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LandHeader {
    /// The mode a change lands in.
    pub(crate) mode: LandMode,
    /// The trimmed `try` command, when the proposal sets one.
    pub(crate) try_text: Option<String>,
}

/// One change folder with everything the task's text sections need.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Change {
    /// The folder's leading digits, or its whole name without digits.
    pub(crate) id: String,
    /// The folder's name.
    pub(crate) folder: String,
    /// The change folder's path.
    pub(crate) path: PathBuf,
    /// Where the folder sits.
    pub(crate) location: Location,
    /// The proposal's title.
    pub(crate) title: String,
    /// The status header.
    pub(crate) status: SpecStatus,
    /// The trimmed approval seal, when there is one.
    pub(crate) approved_hash: Option<String>,
    /// The land lines the proposal sets, when it sets either key.
    pub(crate) land: Option<LandHeader>,
    /// The proposal's dependencies.
    pub(crate) depends_on: Vec<String>,
    /// The proposal's `features.reads`.
    pub(crate) reads: Vec<String>,
    /// The delta spec folders the change writes.
    pub(crate) writes: Vec<String>,
    /// The proposal's goal.
    pub(crate) goal: String,
    /// The proposal's contract.
    pub(crate) contract: String,
    /// The proposal's non-goals.
    pub(crate) non_goals: String,
    /// The proposal's delta.
    pub(crate) delta: String,
    /// The `### Before approval` steps, when non-empty.
    pub(crate) before_approval: Option<String>,
    /// The `### After landing` steps, when non-empty.
    pub(crate) after_landing: Option<String>,
    /// The change's tasks in task-number order.
    pub(crate) tasks: Vec<Task>,
    /// What the change needs next, absent for a rejected change.
    pub(crate) next: Option<NextStep>,
    /// The reason its change-level regression marker gives, when it exists.
    pub(crate) regression_reason: Option<String>,
    /// The changes an active change runs after, empty when none.
    pub(crate) runs_after: Vec<Awaited>,
    /// Whether this change is archived.
    pub(crate) archived: bool,
}

/// Reads a found change folder into its text model.
///
/// # Errors
///
/// Returns the message TypeScript prints when the folder has neither a
/// proposal nor a spec, or when the specs kernel refuses a file.
pub(crate) fn read(
    found: &Found,
    facts: &Facts,
    land: Option<&LandFacts>,
) -> Result<Change, String> {
    let folder = &found.path;
    let proposal_path = folder.join("proposal.md");
    let spec_path = folder.join("spec.md");
    if !proposal_path.is_file() && !spec_path.is_file() {
        return Err(format!(
            "Neither proposal.md nor spec.md found in {}",
            folder.display()
        ));
    }
    let proposal = proposal(&proposal_path, facts.land_default())?;
    let (before_approval, after_landing) = human::read(&proposal_path)?;
    let approved_hash = approved_hash(folder);
    let writes = written_capabilities(folder);
    let tasks = tasks(folder)?;
    let change_regressed = read_marker(&ChangeState::at(folder), StateRecord::Regressed("change"));
    let unmet = unmet(found, &proposal.depends_on, facts)?;
    let steering = steering::has(&tasks, change_regressed.as_ref(), approved_hash.is_some())
        .then_some(Steering {
            sync_verify_red: steering::is_change_sync_verify_red(change_regressed.as_ref()),
        });
    let status = status(found.location, &tasks, approved_hash.is_some(), &unmet);
    let id = id(&found.folder);
    let archive = archive_state(
        found.location,
        approved_hash.is_some(),
        &tasks,
        facts.vcs_enabled(),
        land,
        folder,
    );
    let records = records::read(folder);
    let next = next_step(&NextInput {
        location: found.location,
        id: &id,
        approved: approved_hash.is_some(),
        verify: &proposal.verify,
        brief: folder.join("brief.md").exists(),
        before_approval: before_approval.as_deref(),
        tasks: &tasks,
        change_regressed: change_regressed.as_ref(),
        unmet: &unmet,
        steering,
        circle: facts.circle(&found.folder),
        archive,
        planning_since: records.planning_since.as_deref(),
        paused_until: records.paused_until.as_deref(),
    });
    Ok(Change {
        id,
        folder: found.folder.clone(),
        path: folder.clone(),
        location: found.location,
        title: proposal.title,
        status,
        approved_hash,
        land: proposal.land,
        depends_on: proposal.depends_on,
        reads: proposal.reads,
        writes,
        goal: proposal.goal,
        contract: proposal.contract,
        non_goals: proposal.non_goals,
        delta: proposal.delta,
        before_approval,
        after_landing,
        tasks,
        next,
        regression_reason: change_regressed
            .as_ref()
            .map(|marker| marker.reason.clone()),
        runs_after: Vec::new(),
        archived: found.location == Location::Archived,
    })
}

/// The proposal fields a model reads.
struct ProposalFields {
    /// The trimmed title.
    title: String,
    /// The land lines, when the proposal sets a land key or a try text.
    land: Option<LandHeader>,
    /// The dependency ids.
    depends_on: Vec<String>,
    /// The read capabilities.
    reads: Vec<String>,
    /// The trimmed verify command.
    verify: String,
    /// The trimmed goal.
    goal: String,
    /// The trimmed contract.
    contract: String,
    /// The trimmed non-goals.
    non_goals: String,
    /// The trimmed delta.
    delta: String,
}

/// Reads a proposal, falling back to the folder when it has no proposal.
fn proposal(path: &Path, default: LandMode) -> Result<ProposalFields, String> {
    if !path.is_file() {
        return Ok(ProposalFields {
            title: String::new(),
            land: None,
            depends_on: Vec::new(),
            reads: Vec::new(),
            verify: String::new(),
            goal: String::new(),
            contract: String::new(),
            non_goals: String::new(),
            delta: String::new(),
        });
    }
    let parsed = read_proposal(path).map_err(|error| error.to_string())?;
    Ok(ProposalFields {
        title: parsed.title,
        land: land_header(path, default),
        depends_on: parsed.depends_on,
        reads: parsed.reads,
        verify: parsed.verify,
        goal: parsed.goal,
        contract: parsed.contract,
        non_goals: parsed.non_goals,
        delta: parsed.delta,
    })
}

/// The header land lines a proposal sets, or `None` when it sets neither key.
fn land_header(path: &Path, default: LandMode) -> Option<LandHeader> {
    let text = fs::read_to_string(path).ok()?;
    let land = read_proposal_land(&text);
    if land.land == LandField::Absent && land.try_text.is_none() {
        return None;
    }
    let mode = match land.land {
        LandField::Mode(mode) => mode,
        LandField::Absent | LandField::Invalid => default,
    };
    Some(LandHeader {
        mode,
        try_text: land.try_text,
    })
}

/// The dependencies that still block one change, in proposal order.
fn unmet(found: &Found, depends_on: &[String], facts: &Facts) -> Result<Vec<String>, String> {
    if found.location != Location::Active {
        return Ok(Vec::new());
    }
    if let Some(ids) = facts
        .stacked_waits(found)
        .map_err(|error| error.to_string())?
    {
        return Ok(ids);
    }
    Ok(dependency::unmet(
        found.path.parent().unwrap_or_else(|| Path::new("")),
        depends_on,
    ))
}

/// The change id: its leading digits, else its folder name.
pub(crate) fn id(folder: &str) -> String {
    let digits: String = folder.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        folder.to_owned()
    } else {
        digits
    }
}

/// The trimmed approval seal, or `None` when absent or empty.
fn approved_hash(folder: &Path) -> Option<String> {
    let text = ChangeState::at(folder).read(StateRecord::Approval)?;
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// The delta spec folders the change writes, sorted by name.
pub(crate) fn written_capabilities(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder.join("specs")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

/// Reads every `tasks/*.md` file in task-number order.
pub(crate) fn tasks(folder: &Path) -> Result<Vec<Task>, String> {
    let dir = folder.join("tasks");
    let Ok(entries) = fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let number = name.strip_suffix(".md")?.to_owned();
            Some((number, entry.path()))
        })
        .collect();
    files.sort_by(|left, right| compare_tasks(&left.0, &right.0));
    files
        .into_iter()
        .map(|(number, path)| read_task(folder, &number, &path))
        .collect()
}

/// Orders task names by leading number, then by text.
fn compare_tasks(left: &str, right: &str) -> std::cmp::Ordering {
    match (leading_number(left), leading_number(right)) {
        (Some(left_number), Some(right_number)) => {
            left_number.cmp(&right_number).then_with(|| left.cmp(right))
        }
        _ => left.cmp(right),
    }
}

/// The integer a task name leads with.
fn leading_number(text: &str) -> Option<u128> {
    let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
    if digits.is_empty() {
        None
    } else {
        digits.parse().ok()
    }
}

/// Reads one task file, its markers, result and disclosures.
fn read_task(folder: &Path, number: &str, path: &Path) -> Result<Task, String> {
    let plan = read_task_file(path).map_err(|error| error.to_string())?;
    let state = ChangeState::at(folder);
    let done = state.has(StateRecord::Done(number));
    let running = state.has(StateRecord::Running(number));
    let dead = read_marker(&state, StateRecord::Dead(number));
    let regressed = read_marker(&state, StateRecord::Regressed(number));
    let state_status = state_status(done, running, dead.as_ref(), regressed.as_ref());
    let status = display_status(done, running, dead.as_ref(), regressed.as_ref());
    let result = result(&state, number);
    let disclosures = result.as_deref().and_then(disclosures);
    Ok(Task {
        number: number.to_owned(),
        title: plan.title.clone(),
        status,
        state_status,
        verify: plan.verify.clone(),
        scope: plan.scope.clone(),
        entry: plan.entry.clone(),
        skills: plan.skills.clone(),
        acceptance: plan.acceptance.clone(),
        dead,
        regressed,
        done,
        running,
        result,
        disclosures,
    })
}

/// The status a task line prints: regressed, dead, done, running, then pending.
fn display_status(
    done: bool,
    running: bool,
    dead: Option<&Marker>,
    regressed: Option<&Marker>,
) -> TaskStatus {
    if regressed.is_some() {
        TaskStatus::Regressed
    } else if dead.is_some() {
        TaskStatus::Dead
    } else if done {
        TaskStatus::Done
    } else if running {
        TaskStatus::Running
    } else {
        TaskStatus::Pending
    }
}

/// The status next-step derivation reads: regressed, done, dead, running, pending.
fn state_status(
    done: bool,
    running: bool,
    dead: Option<&Marker>,
    regressed: Option<&Marker>,
) -> TaskStatus {
    if regressed.is_some() {
        TaskStatus::Regressed
    } else if done {
        TaskStatus::Done
    } else if dead.is_some() {
        TaskStatus::Dead
    } else if running {
        TaskStatus::Running
    } else {
        TaskStatus::Pending
    }
}

/// Reads one halt marker, or `None` when it does not exist.
fn read_marker(state: &ChangeState, record: StateRecord<'_>) -> Option<Marker> {
    if !state.has(record) {
        return None;
    }
    let text = state.read(record).unwrap_or_default();
    let (data, body) = match parse_frontmatter(&text) {
        Ok(frontmatter) => (Some(frontmatter.data), frontmatter.body),
        Err(_) => (None, text),
    };
    Some(Marker {
        reason: string_field(data.as_ref(), "reason").unwrap_or_default(),
        stuck: bool_field(data.as_ref(), "stuck"),
        verification_passed: bool_field(data.as_ref(), "verification_passed"),
        diagnostic: trimmed(&body),
    })
}

/// A YAML field's string value.
fn string_field(data: Option<&yaml_rust2::yaml::Hash>, key: &str) -> Option<String> {
    data?
        .get(&Yaml::String(key.to_owned()))?
        .as_str()
        .map(ToOwned::to_owned)
}

/// Whether a YAML field is the boolean `true`.
fn bool_field(data: Option<&yaml_rust2::yaml::Hash>, key: &str) -> bool {
    matches!(
        data.and_then(|data| data.get(&Yaml::String(key.to_owned()))),
        Some(Yaml::Boolean(true))
    )
}

/// The trimmed result file body, or `None` when absent or empty.
fn result(state: &ChangeState, number: &str) -> Option<String> {
    let text = state.read(StateRecord::Result(number))?;
    trimmed(&text)
}

/// The real disclosure names of a result file, in TypeScript's order.
fn disclosures(text: &str) -> Option<String> {
    let sections = parse_result_sections(text);
    let mut names = Vec::new();
    if sections.deviated.is_some() {
        names.push("deviated");
    }
    if sections.missing_context.is_some() {
        names.push("missing context");
    }
    if sections.outside_scope.is_some() {
        names.push("outside scope");
    }
    (!names.is_empty()).then(|| names.join(", "))
}

/// A trimmed text, or `None` when it is empty.
fn trimmed(text: &str) -> Option<String> {
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// The archive state that changes an active or archived change's next step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArchiveState {
    /// No archive state overrides the next step.
    Normal,
    /// An archived change the default branch lacks.
    Unlanded,
    /// An approved active change whose tasks are all done and whose archive stopped.
    Stopped,
}

/// Derives the archive state the next step reads.
fn archive_state(
    location: Location,
    approved: bool,
    tasks: &[Task],
    vcs_enabled: bool,
    land: Option<&LandFacts>,
    folder: &Path,
) -> ArchiveState {
    if location == Location::Archived && vcs_enabled && land.is_some_and(|land| !land.landed) {
        return ArchiveState::Unlanded;
    }
    if location == Location::Active
        && approved
        && !tasks.is_empty()
        && tasks.iter().all(|task| task.status == TaskStatus::Done)
        && archive_tried(folder)
    {
        return ArchiveState::Stopped;
    }
    ArchiveState::Normal
}

/// Derives the status header from the archive, approval, task markers and dependencies.
fn status(location: Location, tasks: &[Task], approved: bool, unmet: &[String]) -> SpecStatus {
    if location == Location::Archived {
        return SpecStatus::Done;
    }
    if !approved {
        return SpecStatus::Unapproved;
    }
    if tasks
        .iter()
        .any(|task| task.status == TaskStatus::Regressed)
    {
        return SpecStatus::Regressed;
    }
    if tasks.iter().any(|task| task.status == TaskStatus::Dead) {
        return SpecStatus::Dead;
    }
    if tasks.iter().any(|task| task.status == TaskStatus::Running) {
        return SpecStatus::Running;
    }
    if !tasks.is_empty() && tasks.iter().all(|task| task.status == TaskStatus::Done) {
        return SpecStatus::Done;
    }
    if !unmet.is_empty() {
        return SpecStatus::Blocked;
    }
    if tasks
        .iter()
        .any(|task| task.state_status == TaskStatus::Pending)
    {
        SpecStatus::Pending
    } else {
        SpecStatus::Done
    }
}

/// The inputs one next step is derived from.
struct NextInput<'a> {
    /// Where the change sits.
    location: Location,
    /// The change's id.
    id: &'a str,
    /// Whether the change holds a non-empty approval seal.
    approved: bool,
    /// The proposal's verify command.
    verify: &'a str,
    /// Whether the change has a brief.
    brief: bool,
    /// The before-approval steps, when non-empty.
    before_approval: Option<&'a str>,
    /// The change's tasks.
    tasks: &'a [Task],
    /// The change-level regression marker, when it exists.
    change_regressed: Option<&'a Marker>,
    /// The unmet dependencies, in proposal order.
    unmet: &'a [String],
    /// The active steering trigger marker, when there is one.
    steering: Option<Steering>,
    /// The circle the change's stacked approvals wait in, when there is one.
    circle: Option<&'a StackCircle>,
    /// The archive state that overrides the next step, when there is one.
    archive: ArchiveState,
    /// When a live planner started, as people read it.
    planning_since: Option<&'a str>,
    /// When a holding usage pause ends, as people read it.
    paused_until: Option<&'a str>,
}

/// A marker that an approved change has an active steering trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Steering {
    /// Whether the first trigger is the change-level `sync_verify_red` regression.
    sync_verify_red: bool,
}

/// Derives what the change needs next, without planner, auto-steer or pause records.
fn next_step(input: &NextInput<'_>) -> Option<NextStep> {
    if input.location == Location::Rejected {
        return None;
    }
    if input.location == Location::Archived {
        if let Some(steering) = input.steering {
            return Some(NextStep::dead_steering(input.id, steering.sync_verify_red));
        }
        return Some(if input.archive == ArchiveState::Unlanded {
            NextStep::archived_not_landed(input.id)
        } else {
            NextStep::landed()
        });
    }
    if !input.approved {
        if let Some(since) = input.planning_since {
            return Some(NextStep::planning(input.id, since));
        }
        return Some(unapproved_next(input));
    }
    if let Some(steering) = input.steering {
        return Some(NextStep::dead_steering(input.id, steering.sync_verify_red));
    }
    let state = next_state_status(input.tasks, input.change_regressed.is_some(), input.unmet);
    if let Some(task) = input
        .tasks
        .iter()
        .find(|task| matches!(task.state_status, TaskStatus::Dead | TaskStatus::Regressed))
    {
        return Some(NextStep::dead_retry(input.id, Some(&task.number)));
    }
    if matches!(state, SpecStatus::Dead | SpecStatus::Regressed) {
        return Some(NextStep::dead_retry(input.id, None));
    }
    if let Some(circle) = input.circle
        && !input.tasks.iter().any(|task| task.running)
    {
        return Some(NextStep::circle(circle));
    }
    if state == SpecStatus::Blocked {
        return Some(NextStep::blocked(input.unmet));
    }
    if input.archive == ArchiveState::Stopped {
        return Some(NextStep::archive_stopped(input.id));
    }
    Some(NextStep::running(
        input.id,
        input.paused_until,
        state == SpecStatus::Pending,
    ))
}

/// The next step of a change that has no approval seal.
fn unapproved_next(input: &NextInput<'_>) -> NextStep {
    let verify = input.verify.trim();
    if verify.is_empty() || placeholder::is_placeholder(verify) {
        return NextStep::unplanned(input.id, input.brief);
    }
    NextStep::ready_for_approval(input.id, input.before_approval.is_some())
}

/// The status TypeScript's `deriveSpecState` gives an approved change.
fn next_state_status(tasks: &[Task], change_regressed: bool, unmet: &[String]) -> SpecStatus {
    if change_regressed
        || tasks
            .iter()
            .any(|task| matches!(task.state_status, TaskStatus::Regressed))
    {
        return SpecStatus::Regressed;
    }
    if tasks
        .iter()
        .any(|task| matches!(task.state_status, TaskStatus::Dead))
    {
        return SpecStatus::Dead;
    }
    if tasks
        .iter()
        .any(|task| matches!(task.state_status, TaskStatus::Running))
    {
        return SpecStatus::Running;
    }
    if !unmet.is_empty() {
        return SpecStatus::Blocked;
    }
    if tasks
        .iter()
        .any(|task| matches!(task.state_status, TaskStatus::Pending))
    {
        SpecStatus::Pending
    } else {
        SpecStatus::Done
    }
}
