//! What an app's handler hands back when it takes time.

// Only some components use it.
#![cfg_attr(not(feature = "all"), allow(dead_code))]

use gpui::Task;
use std::{
    fmt::Debug,
    pin::Pin,
    task::{Context, Poll, Waker},
};

/// The app's work, without its error: components only show that it failed. Dropping it drops the
/// task.
pub(crate) type Work<T = ()> = Pin<Box<dyn Future<Output = Result<T, ()>>>>;

pub(crate) fn work<T: 'static, E: Debug + 'static>(task: Task<Result<T, E>>) -> Work<T> {
    Box::pin(async move { task.await.map_err(|_| ()) })
}

/// The outcome, if it is there without waiting. Otherwise `work` can still be awaited.
pub(crate) fn at_once<T>(work: &mut Work<T>) -> Option<Result<T, ()>> {
    match work.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(outcome) => Some(outcome),
        Poll::Pending => None,
    }
}
