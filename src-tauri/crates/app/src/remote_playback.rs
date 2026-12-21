use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use crate::queue::{Direction, RepeatMode};

#[derive(Debug, Clone)]
pub struct DetachedQueue<E> {
    pub entries: Vec<E>,
    pub index: usize,
}

pub struct DetachedSession<E> {
    inner: Mutex<Option<DetachedQueue<E>>>,
    /// Names the current state of the session, so a caller can undo its
    /// own work and nobody else's — see [`Self::set`] and
    /// [`Self::clear_if`].
    ///
    /// **Every mutation that makes the session somebody else's business
    /// bumps this**, not just an install: a navigation counts too. A token
    /// that survived a `seek_to` would let a start whose load was
    /// superseded clear the session the user has since jumped inside, and
    /// nothing would be driving the queue they can hear.
    ///
    /// Written only while holding `inner`, so a reader holding that same
    /// lock sees the queue and the number naming it as one consistent
    /// pair.
    revisions: AtomicU64,
}

impl<E> Default for DetachedSession<E> {
    fn default() -> Self {
        Self {
            inner: Mutex::new(None),
            revisions: AtomicU64::new(0),
        }
    }
}

impl<E: Clone> DetachedSession<E> {
    /// Drop any active session. Called whenever a library track or a radio
    /// stream becomes current, so the next advance can't act on a
    /// queue the user has moved on from. A no-op when none is active.
    pub fn clear(&self) {
        *self.inner.lock().expect("detached session poisoned") = None;
    }

    /// Whether this session's queue is currently driving playback.
    pub fn is_active(&self) -> bool {
        self.inner
            .lock()
            .expect("detached session poisoned")
            .is_some()
    }

    /// Install a fresh queue, replacing any current one. Returns the
    /// revision naming the session it just installed, for
    /// [`Self::clear_if`].
    pub fn set(&self, queue: DetachedQueue<E>) -> u64 {
        let mut guard = self.inner.lock().expect("detached session poisoned");
        let revision = self.revisions.fetch_add(1, Ordering::AcqRel) + 1;
        *guard = Some(queue);
        revision
    }

    /// Drop the session only if `revision` still names it — the rollback
    /// half of [`Self::set`].
    ///
    /// A caller that installed a session and then found out it should not
    /// have (its load was superseded, #622) cannot simply
    /// [`clear`](Self::clear): by then the session may be a newer one
    /// someone else installed, or the same one the user has navigated
    /// inside, and dropping either would strand the queue they are
    /// actually listening to. Returns whether it cleared anything.
    pub fn clear_if(&self, revision: u64) -> bool {
        let mut guard = self.inner.lock().expect("detached session poisoned");
        if self.revisions.load(Ordering::Acquire) != revision {
            return false;
        }
        let had = guard.is_some();
        *guard = None;
        had
    }

    /// [`Self::clear_if`] for a caller that can put back what it replaced: a
    /// start that could not play, whose `queue` is still what is being heard.
    ///
    /// Not once the session has been cleared since: [`Self::clear`] keeps the
    /// revision, and what clears a session without installing one, a profile
    /// switch or the hand-off of a crossfade, has made it nobody's. Putting the
    /// queues back then would hand a profile the queues of the one it replaced.
    pub fn restore_if(&self, revision: u64, queue: Option<DetachedQueue<E>>) -> bool {
        let mut guard = self.inner.lock().expect("detached session poisoned");
        if guard.is_none() || self.revisions.load(Ordering::Acquire) != revision {
            return false;
        }
        self.revisions.fetch_add(1, Ordering::AcqRel);
        *guard = queue;
        true
    }

    /// The whole queue and its cursor, to put back with [`Self::restore_if`].
    pub fn queue(&self) -> Option<DetachedQueue<E>> {
        self.inner
            .lock()
            .expect("detached session poisoned")
            .clone()
    }

    /// Where the cursor is, if a session is active.
    pub fn cursor(&self) -> Option<usize> {
        self.inner
            .lock()
            .expect("detached session poisoned")
            .as_ref()
            .map(|queue| queue.index)
    }

    /// The entry the cursor points at, cloned out of the lock.
    pub fn current(&self) -> Option<E> {
        let guard = self.inner.lock().expect("detached session poisoned");
        guard.as_ref().and_then(|q| q.entries.get(q.index).cloned())
    }

    /// A snapshot of the whole queue and its cursor, for the queue panel.
    pub fn snapshot(&self) -> Option<(Vec<E>, usize)> {
        let guard = self.inner.lock().expect("detached session poisoned");
        guard.as_ref().map(|q| (q.entries.clone(), q.index))
    }

    /// Move the cursor to an absolute position (clamped) and return the
    /// entry there. Used when the user clicks a row in the queue panel.
    pub fn seek_to(&self, index: usize) -> Option<E> {
        let mut guard = self.inner.lock().expect("detached session poisoned");
        let queue = guard.as_mut()?;
        if queue.entries.is_empty() {
            return None;
        }
        // A navigation makes the session the navigator's, so it takes a
        // fresh revision: an earlier start's rollback must no longer match.
        self.revisions.fetch_add(1, Ordering::AcqRel);
        queue.index = index.min(queue.entries.len() - 1);
        queue.entries.get(queue.index).cloned()
    }

    /// Move the cursor one step and return the entry it lands on. Returns
    /// `None` — and clears the session — when the step runs off the end
    /// with repeat off, matching [`crate::queue::advance`]'s semantics for
    /// the local queue.
    pub fn step(&self, direction: Direction, repeat: RepeatMode) -> Option<E> {
        let mut guard = self.inner.lock().expect("detached session poisoned");
        let queue = guard.as_mut()?;
        // Same as `seek_to`: stepping is a navigation, and the session that
        // comes out of it is no longer the one an earlier start installed.
        self.revisions.fetch_add(1, Ordering::AcqRel);
        match advance_index(queue.entries.len(), queue.index, direction, repeat) {
            Some(next) => {
                queue.index = next;
                queue.entries.get(next).cloned()
            }
            None => {
                *guard = None;
                None
            }
        }
    }
}

/// Where the cursor lands after one step, or `None` to stop. Pure, so the
/// wrap / clamp / stop rules are unit-testable without a queue. Mirrors
/// [`crate::queue::advance`]:
///   - repeat-one replays the same slot in either direction;
///   - next stops (`None`) at the end with repeat off, else wraps;
///   - previous clamps at 0 with repeat off, else wraps to the end.
fn advance_index(
    len: usize,
    index: usize,
    direction: Direction,
    repeat: RepeatMode,
) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match (direction, repeat) {
        (_, RepeatMode::One) => Some(index),
        (Direction::Next, RepeatMode::Off) => {
            if index + 1 >= len {
                None
            } else {
                Some(index + 1)
            }
        }
        (Direction::Next, RepeatMode::All) => Some((index + 1) % len),
        (Direction::Previous, RepeatMode::Off) => Some(index.saturating_sub(1)),
        (Direction::Previous, RepeatMode::All) => {
            if index == 0 {
                Some(len - 1)
            } else {
                Some(index - 1)
            }
        }
    }
}

#[cfg(test)]
mod tests;
