//! The HTTP transport: an axum server on a loopback listener, with the
//! request guard and the operation routes around it (ADR 034 section 1).

use std::io;
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;

use axum::middleware;
use tokio::runtime::Runtime;

use crate::{Dispatch, dashboard::Dashboard};

mod actions;
mod answers;
mod commands;
mod events;
mod files;
mod guard;
mod pages;
mod paths;
mod proof;
mod routes;

pub use events::Announcer;

/// One project's turn to write, shared by commands, uploads and taps.
pub(crate) type Turn = Arc<tokio::sync::Mutex<()>>;

/// Settings the HTTP server reads from `[serve]`.
///
/// Implements: rust-server/http-server
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpSettings {
    /// Host names besides loopback the server answers to.
    pub allowed_hosts: Vec<String>,
    /// How many calls into `Dispatch` may run at once.
    pub max_calls: u64,
    /// The built dashboard files the server shows.
    pub dashboard: Dashboard,
}

/// The running HTTP server: an async runtime of its own around the router.
///
/// Implements: rust-server/http-server
pub struct HttpServer {
    /// The address the listener is bound to.
    address: SocketAddr,
    /// The handle that announces change events to connected streams.
    announcer: Announcer,
    /// The runtime the server runs on, taken when it stops.
    runtime: Option<Runtime>,
}

impl HttpServer {
    /// Starts answering on the given listener until the returned server drops.
    ///
    /// Each call into `Dispatch` runs on one of at most `max_calls` blocking
    /// threads; the rest wait in tokio's queue.
    ///
    /// # Errors
    ///
    /// Returns the IO error when the listener cannot be read, set
    /// non-blocking or handed to tokio, when the system gives no random bytes
    /// for the write tokens, or when the runtime cannot be built.
    ///
    /// Implements: rust-server/http-server
    pub fn start(
        listener: TcpListener,
        dispatch: Dispatch,
        settings: HttpSettings,
    ) -> io::Result<Self> {
        let address = listener.local_addr()?;
        listener.set_nonblocking(true)?;
        let tap_token = proof::Token::generate()?;
        let command_token = proof::Token::generate()?;
        let server = dispatch.is_server();
        let max_calls = usize::try_from(settings.max_calls)
            .unwrap_or(usize::MAX)
            .max(1);
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .max_blocking_threads(max_calls)
            .build()?;
        let announcer = Announcer::new();
        let projects: Vec<String> = dispatch
            .projects()
            .iter()
            .map(|project| project.name.clone())
            .collect();
        let guard = guard::Guard::new(address.port(), settings.allowed_hosts, projects, server);
        let taps = proof::Proof::new(guard.clone(), tap_token);
        let commands = proof::Proof::new(guard.clone(), command_token);
        let router = routes::router(dispatch, &announcer, &taps, &commands, settings.dashboard);
        let router = router.layer(middleware::from_fn_with_state(guard, guard::check));
        let entered = runtime.enter();
        let listener = tokio::net::TcpListener::from_std(listener)?;
        runtime.spawn(async move {
            let _ = axum::serve(listener, router).await;
        });
        drop(entered);
        Ok(Self {
            address,
            announcer,
            runtime: Some(runtime),
        })
    }

    /// The bound address the server answers on.
    ///
    /// Implements: rust-server/http-server
    #[must_use]
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// The handle that announces change events to the open streams.
    ///
    /// Implements: rust-server/http-server
    #[must_use]
    pub fn announcer(&self) -> Announcer {
        self.announcer.clone()
    }

    /// Calls `ready`, then returns after the first SIGINT or SIGTERM.
    ///
    /// The signal handlers are installed before `ready` runs, so a signal
    /// sent after it returns is not lost. Calls that still run are not waited
    /// for.
    ///
    /// Implements: rust-server/http-server
    pub fn run_until_signal<F: FnOnce()>(mut self, ready: F) {
        let Some(runtime) = self.runtime.take() else {
            return;
        };
        let _ = runtime.block_on(wait_for_signal(ready));
        runtime.shutdown_background();
    }
}

/// Listens for SIGINT and SIGTERM, calls `ready`, then waits for the first.
async fn wait_for_signal<F: FnOnce()>(ready: F) -> io::Result<()> {
    use tokio::signal::unix::{SignalKind, signal};

    let mut interrupt = signal(SignalKind::interrupt())?;
    let mut terminate = signal(SignalKind::terminate())?;
    ready();
    tokio::select! {
        _ = interrupt.recv() => {}
        _ = terminate.recv() => {}
    }
    Ok(())
}
