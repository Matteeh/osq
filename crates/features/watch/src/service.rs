//! The watch service's records, log, pass lines, build key and restart rule.
//!
//! Each requirement is one small module here: the records, the log, the pass
//! lines, the build key and the restart rule. The loop, the supervisor, the
//! start and the stop are the feature's thin orchestrators.

mod build;
mod lines;
mod log;
mod records;
mod restart;
mod time;

pub use build::{BuildKey, build_changed, build_key};
pub use lines::pass_lines;
pub use log::append_watch_log;
pub use records::{
    record_names_pid, remove_watch_record, write_server_record, write_service_record,
    write_watcher_record,
};
pub use restart::{LoopExit, Restart, Supervised, next_restart};
