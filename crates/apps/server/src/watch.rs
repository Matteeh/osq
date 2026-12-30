//! The project watch: one change news reader that gives each item to the
//! server's announcer (ADR 034 section 8).

use std::path::{Path, PathBuf};
use std::thread;

use osq_kernel_config::Config;
use osq_kernel_loop::{ChangeNews, NewsStop, NewsTiming, WakeError};

use crate::Announcer;

/// Starts one change news reader of the project on a thread of its own and
/// returns the handle that stops it.
///
/// # Errors
///
/// Returns the [`WakeError`] when a folder of the project cannot be watched.
///
/// Implements: rust-server/project-watch
pub(crate) fn start(
    root: &Path,
    config: &Config,
    announcer: Announcer,
) -> Result<NewsStop, WakeError> {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let timing = NewsTiming {
        gather: config.serve.event_debounce,
        poll: config.watch.poll,
    };
    let news = ChangeNews::open(root, &home, config, timing)?;
    let stop = news.stopper();
    thread::spawn(move || {
        for ids in news {
            announcer.changed(ids);
        }
    });
    Ok(stop)
}
