//! The watch feature: runs the loop in a terminal or under its own supervisor.
//!
//! A feature crate depends only on kernel crates and core, never on another
//! feature (ADR 022). The service's records, log, pass lines, build key and
//! restart rule live in a private service module.

mod feature;
mod run_loop;
mod server;
mod service;
mod start;
mod stop;
mod supervise;

pub use feature::WatchFeature;
pub use service::{
    BuildKey, LoopExit, Restart, Supervised, append_watch_log, build_changed, build_key,
    next_restart, pass_lines, record_names_pid, remove_watch_record, write_server_record,
    write_service_record, write_watcher_record,
};
