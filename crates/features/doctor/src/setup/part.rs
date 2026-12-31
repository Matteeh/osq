//! One part of the loop: an agent, a script, a check of osq, or a person.

use osq_core::event::FailureReason;
use serde_json::{Value, json};

/// Who does the work of a part.
#[derive(Debug, Clone, Copy)]
pub(super) enum Kind {
    /// A person.
    You,
    /// An agent the project chose.
    Agent,
    /// A command the project chose.
    Script,
    /// osq itself.
    Osq,
}

impl Kind {
    /// The word the document writes.
    const fn as_str(self) -> &'static str {
        match self {
            Self::You => "you",
            Self::Agent => "agent",
            Self::Script => "script",
            Self::Osq => "osq",
        }
    }
}

/// Whether a part runs.
#[derive(Debug, Clone, Copy)]
pub(super) enum State {
    /// It runs.
    On,
    /// The project has not set it.
    Off,
    /// The project has set it, but osq does not run it.
    Idle,
}

impl State {
    /// `On` when `on` holds, and `Off` otherwise.
    pub(super) const fn on(on: bool) -> Self {
        if on { Self::On } else { Self::Off }
    }

    /// The word the document writes.
    const fn as_str(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::Off => "off",
            Self::Idle => "idle",
        }
    }
}

/// One part of the loop, as the document writes it.
#[derive(Debug, Clone)]
pub(super) struct Part {
    /// Its own name in the document.
    pub(super) id: &'static str,
    /// The step of the loop it is on.
    pub(super) at: &'static str,
    /// Who does its work.
    pub(super) kind: Kind,
    /// What a person calls it.
    pub(super) name: &'static str,
    /// What it does, in one sentence.
    pub(super) note: &'static str,
    /// Whether it runs.
    pub(super) state: State,
    /// The model, command or limit it runs with.
    pub(super) detail: Option<String>,
    /// The key of `osq.toml` that changes it.
    pub(super) setting: Option<&'static str>,
    /// The reasons it stops work for.
    pub(super) stops: &'static [FailureReason],
}

impl Part {
    /// A part of `kind` that runs, with nothing to set and nothing it stops.
    pub(super) const fn new(
        (at, id): (&'static str, &'static str),
        kind: Kind,
        name: &'static str,
        note: &'static str,
    ) -> Self {
        Self {
            id,
            at,
            kind,
            name,
            note,
            state: State::On,
            detail: None,
            setting: None,
            stops: &[],
        }
    }

    /// The part with the key that changes it, its state and its detail.
    pub(super) fn set(
        mut self,
        setting: &'static str,
        state: State,
        detail: Option<String>,
    ) -> Self {
        self.setting = Some(setting);
        self.state = state;
        self.detail = detail;
        self
    }

    /// The part with the reasons it stops work for.
    pub(super) const fn stopping(mut self, stops: &'static [FailureReason]) -> Self {
        self.stops = stops;
        self
    }

    /// The part as the document writes it.
    pub(super) fn json(&self) -> Value {
        let stops: Vec<&str> = self.stops.iter().map(|reason| reason.as_str()).collect();
        json!({
            "id": self.id,
            "at": self.at,
            "kind": self.kind.as_str(),
            "name": self.name,
            "note": self.note,
            "state": self.state.as_str(),
            "detail": self.detail,
            "setting": self.setting,
            "stops": stops,
        })
    }
}
