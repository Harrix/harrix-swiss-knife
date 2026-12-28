//! Cooperative cancel for background jobs started from a toast.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Shared cancel flag for one toast-backed job.
#[derive(Clone, Debug)]
pub struct Token {
    flag: Arc<AtomicBool>,
}

impl Token {
    /// Create a live (not cancelled) token.
    pub fn new() -> Self {
        Self {
            flag: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Request cancellation. Command wait loops kill the child process.
    pub fn cancel(&self) {
        self.flag.store(true, Ordering::SeqCst);
    }

    /// Whether the user cancelled this job.
    pub fn is_cancelled(&self) -> bool {
        self.flag.load(Ordering::SeqCst)
    }

    /// Clone the atomic flag for rslib command polling.
    pub fn flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.flag)
    }
}

impl Default for Token {
    fn default() -> Self {
        Self::new()
    }
}

thread_local! {
    static CURRENT: RefCell<Option<Token>> = const { RefCell::new(None) };
}

/// Install `token` on this worker thread so `run_command` can observe cancel.
pub fn install(token: &Token) {
    CURRENT.with(|slot| *slot.borrow_mut() = Some(token.clone()));
    harrix_rslib::dev::set_thread_cancel_flag(Some(token.flag()));
}

/// Clear the worker-thread cancel flag after the job finishes.
pub fn clear() {
    CURRENT.with(|slot| *slot.borrow_mut() = None);
    harrix_rslib::dev::set_thread_cancel_flag(None);
}

/// Whether the current worker thread's job was cancelled.
pub fn cancelled() -> bool {
    CURRENT.with(|slot| slot.borrow().as_ref().is_some_and(Token::is_cancelled))
}
