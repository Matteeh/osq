//! Change events: one broadcast sender every open stream reads from.

use std::convert::Infallible;

use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::sse::{Event, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodRouter, get};
use futures_util::stream::unfold;
use serde_json::json;
use tokio::sync::broadcast;
use tokio::sync::broadcast::error::RecvError;

/// How many events wait in the channel for a slow client.
const CHANNEL_SIZE: usize = 64;

/// The id a browser keeps and sends back when it connects again.
const STREAM_ID: &str = "osq";

/// A cloneable handle that sends one change event to every connected client.
///
/// Implements: rust-server/change-events
#[derive(Clone, Debug)]
pub struct Announcer {
    /// The broadcast sender every stream subscribes to.
    sender: broadcast::Sender<Vec<u64>>,
}

impl Announcer {
    /// Builds an announcer with no connected clients.
    pub(crate) fn new() -> Self {
        let (sender, _) = broadcast::channel(CHANNEL_SIZE);
        Self { sender }
    }

    /// Sends one `changed` event with `ids` to every connected client.
    ///
    /// With no client connected it does nothing.
    ///
    /// Implements: rust-server/change-events
    pub fn changed(&self, ids: Vec<u64>) {
        let _ = self.sender.send(ids);
    }

    /// Subscribes a new stream to later events.
    fn subscribe(&self) -> broadcast::Receiver<Vec<u64>> {
        self.sender.subscribe()
    }
}

/// Builds the GET and HEAD handler for one project's event stream.
pub(crate) fn route(announcer: Announcer) -> MethodRouter {
    get(move |headers: HeaderMap| {
        let announcer = announcer.clone();
        async move { answer(&announcer, headers.contains_key("last-event-id")) }
    })
}

/// Answers a stream request, with a change event first when it connects again.
fn answer(announcer: &Announcer, reconnect: bool) -> Response {
    let receiver = announcer.subscribe();
    let first = if reconnect {
        let data = json!({ "ids": [] }).to_string();
        Event::default().id(STREAM_ID).event("changed").data(data)
    } else {
        Event::default().id(STREAM_ID)
    };
    let stream = unfold(
        (Some(first), receiver),
        |(pending, mut receiver)| async move {
            if let Some(event) = pending {
                return Some((Ok::<Event, Infallible>(event), (None, receiver)));
            }
            let event = match receiver.recv().await {
                Ok(ids) => changed(&ids),
                Err(RecvError::Lagged(_)) => changed(&[]),
                Err(RecvError::Closed) => return None,
            };
            Some((Ok::<Event, Infallible>(event), (None, receiver)))
        },
    );
    let mut response = Sse::new(stream).into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/event-stream; charset=utf-8"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Builds one `changed` event carrying the given change ids.
fn changed(ids: &[u64]) -> Event {
    let data = json!({ "ids": ids }).to_string();
    Event::default().event("changed").data(data)
}
