//! The osq server: transports translate requests, and dispatch is the one door
//! to the features (ADR 034).

mod dispatch;
mod http;
mod serve;

pub use dispatch::{Caller, Dispatch, DispatchError, Project, Request};
pub use http::{HttpServer, HttpSettings};
pub use serve::ServeFeature;
