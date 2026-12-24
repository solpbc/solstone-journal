// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use axum::body::Body;
use axum::body::HttpBody;
use axum::http::{Request, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll};

/// Supplied by the journal's consent owner to its agent capability control.
/// Request data cannot construct or replace the current-operation callback.
#[derive(Clone)]
pub struct PendingAgentsConsentCancel(std::sync::Arc<dyn Fn() + Send + Sync>);

impl PendingAgentsConsentCancel {
    pub fn new(cancel: impl Fn() + Send + Sync + 'static) -> Self {
        Self(std::sync::Arc::new(cancel))
    }

    pub fn cancel(&self) {
        (self.0)();
    }
}

/// Set once nobody is waiting for an admitted request's answer. The handler runs
/// on either way; a long read that changes nothing can look here and end early.
/// Not for a coalesced read: its run carries only the first asker's sign, and the
/// others may still be waiting.
#[derive(Clone, Debug, Default)]
pub struct ClientGone(pub Arc<AtomicBool>);

struct GoneOnDrop(ClientGone);

impl Drop for GoneOnDrop {
    fn drop(&mut self) {
        self.0.0.store(true, Ordering::Relaxed);
    }
}

struct AdmittedBody<G> {
    body: Body,
    admission: Option<Box<G>>,
}

impl<G: Send + 'static> HttpBody for AdmittedBody<G> {
    type Data = axum::body::Bytes;
    type Error = axum::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
    ) -> Poll<Option<Result<hyper::body::Frame<Self::Data>, Self::Error>>> {
        let result = Pin::new(&mut self.body).poll_frame(context);
        if matches!(&result, Poll::Ready(None)) {
            self.admission.take();
        }
        result
    }

    fn is_end_stream(&self) -> bool {
        self.body.is_end_stream()
    }

    fn size_hint(&self) -> hyper::body::SizeHint {
        self.body.size_hint()
    }
}

/// Retain admission through the handler, its awaited blocking work, and its
/// response body. Losing the client stops waiting for the response, not the
/// admitted handler, which can learn of it from [`ClientGone`]. The original
/// guard moves into the completed response.
pub async fn run_admitted(
    admission: impl Send + 'static,
    mut request: Request<Body>,
    next: Next,
) -> Response {
    let gone = ClientGone::default();
    request.extensions_mut().insert(gone.clone());
    // Dropped with this future, which ends when the connection does.
    let _waiting = GoneOnDrop(gone);
    let work = tokio::spawn(async move {
        let response = next.run(request).await;
        let (parts, body) = response.into_parts();
        Response::from_parts(
            parts,
            Body::new(AdmittedBody {
                body,
                admission: Some(Box::new(admission)),
            }),
        )
    });
    match work.await {
        Ok(response) => response,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
