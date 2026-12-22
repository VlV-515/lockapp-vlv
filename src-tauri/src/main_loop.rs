//! Work for the next turn of the main loop.

use std::cell::Cell;

use block2::RcBlock;
use objc2_foundation::NSOperationQueue;

/// Runs something after the current event. Must be called on the main thread.
pub fn later(action: impl FnOnce() + 'static) {
    let action = Cell::new(Some(action));
    let block = RcBlock::new(move || {
        if let Some(action) = action.take() {
            action();
        }
    });
    // SAFETY: the main queue runs the block on the main thread, where it was created.
    unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&block) };
}
