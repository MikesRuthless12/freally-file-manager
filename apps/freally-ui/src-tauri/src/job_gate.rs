//! One job at a time (owner, 2026-11-17: "it only does one at a time",
//! TeraCopy's way): a job added while others run waits, queued, and starts
//! when it is its turn, first in, first out. How many may run at once is
//! Settings ▸ General ▸ "Jobs at once" (1 by default; 0 is no limit), read
//! each time a job asks, so a change applies to the jobs still waiting.
//!
//! A job cancelled while it waits leaves the line and never starts.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::Notify;

#[derive(Default)]
struct Line {
    running: usize,
    waiting: VecDeque<u64>,
}

#[derive(Default)]
pub struct JobGate {
    line: Mutex<Line>,
    turn: Notify,
}

/// A job's place among those running; gives it back when dropped.
pub struct Slot {
    gate: Arc<JobGate>,
}

impl Drop for Slot {
    fn drop(&mut self) {
        let mut line = self.gate.line.lock().unwrap_or_else(|p| p.into_inner());
        line.running = line.running.saturating_sub(1);
        drop(line);
        self.gate.turn.notify_waiters();
    }
}

/// A job's place in the line while it waits. Dropped without being taken
/// (its wait cancelled, its task aborted, a panic), it leaves the line and
/// wakes the next: left there, at the head, it blocked every job after it
/// for good (Gemini's review, B-25).
struct InLine<'a> {
    gate: &'a JobGate,
    id: u64,
    left: bool,
}

impl InLine<'_> {
    /// The job is out of the line (it started, or left on its own).
    fn leave(mut self) {
        self.left = true;
    }
}

impl Drop for InLine<'_> {
    fn drop(&mut self) {
        if self.left {
            return;
        }
        let mut line = self.gate.line.lock().unwrap_or_else(|p| p.into_inner());
        line.waiting.retain(|w| *w != self.id);
        drop(line);
        self.gate.turn.notify_waiters();
    }
}

/// Whether the job at the head of the line may start. Pure.
pub fn may_start(running: usize, limit: usize, first_in_line: bool) -> bool {
    first_in_line && (limit == 0 || running < limit)
}

impl JobGate {
    /// Wait for job `id`'s turn. `limit` is read at each check (0: no
    /// limit); `cancelled` is asked while waiting. `None` when the job
    /// was cancelled before its turn came.
    pub async fn wait(
        self: &Arc<Self>,
        id: u64,
        limit: impl Fn() -> usize,
        cancelled: impl Fn() -> bool,
    ) -> Option<Slot> {
        self.line
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .waiting
            .push_back(id);
        let place = InLine {
            gate: self,
            id,
            left: false,
        };
        loop {
            // Registered before the check, so a release in between is not missed.
            let turn = self.turn.notified();
            {
                let mut line = self.line.lock().unwrap_or_else(|p| p.into_inner());
                if cancelled() {
                    // Leaving through the guard: out of the line, the next woken.
                    drop(line);
                    drop(place);
                    return None;
                }
                let first = line.waiting.front() == Some(&id);
                if may_start(line.running, limit(), first) {
                    line.waiting.pop_front();
                    line.running += 1;
                    drop(line);
                    place.leave();
                    // The next in line may start too (a limit above 1).
                    self.turn.notify_waiters();
                    return Some(Slot {
                        gate: Arc::clone(self),
                    });
                }
            }
            // A cancel or a Settings change wakes nobody: look again soon.
            let _ = tokio::time::timeout(Duration::from_millis(250), turn).await;
        }
    }

    /// Jobs waiting for their turn.
    pub fn waiting(&self) -> usize {
        self.line
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .waiting
            .len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    /// B-25 (Gemini, 2026-12-01): a job whose wait was dropped (its task
    /// aborted) stayed at the head of the line, and every job after it
    /// waited for good.
    #[tokio::test]
    async fn a_dropped_wait_leaves_the_line() {
        let gate = Arc::new(JobGate::default());
        let first = gate.wait(1, || 1, || false).await.unwrap();
        let g = Arc::clone(&gate);
        let second = tokio::spawn(async move { g.wait(2, || 1, || false).await.is_some() });
        tokio::time::sleep(Duration::from_millis(50)).await;
        second.abort();
        let _ = second.await;
        drop(first);
        let third =
            tokio::time::timeout(Duration::from_secs(2), gate.wait(3, || 1, || false)).await;
        assert!(
            matches!(third, Ok(Some(_))),
            "the line was stuck behind a dropped wait"
        );
        assert_eq!(gate.waiting(), 0);
    }

    #[test]
    fn only_the_first_in_line_starts_and_only_under_the_limit() {
        assert!(may_start(0, 1, true));
        assert!(!may_start(1, 1, true), "one at a time");
        assert!(!may_start(0, 1, false), "not its turn");
        assert!(may_start(5, 0, true), "0 is no limit");
        assert!(may_start(2, 3, true));
    }

    #[tokio::test]
    async fn one_at_a_time_in_the_order_they_came() {
        let gate = Arc::new(JobGate::default());
        let first = gate
            .wait(1, || 1, || false)
            .await
            .expect("the first starts at once");
        let g = Arc::clone(&gate);
        let second = tokio::spawn(async move { g.wait(2, || 1, || false).await.map(|_| 2) });
        let g = Arc::clone(&gate);
        let third = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(20)).await;
            g.wait(3, || 1, || false).await.map(|_| 3)
        });
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(gate.waiting(), 2, "both wait while the first runs");
        drop(first);
        assert_eq!(second.await.unwrap(), Some(2));
        assert_eq!(third.await.unwrap(), Some(3));
    }

    #[tokio::test]
    async fn a_job_cancelled_while_waiting_never_starts_and_leaves_the_line() {
        let gate = Arc::new(JobGate::default());
        let _running = gate.wait(1, || 1, || false).await.unwrap();
        let cancel = Arc::new(AtomicBool::new(false));
        let c = Arc::clone(&cancel);
        let g = Arc::clone(&gate);
        let waiter = tokio::spawn(async move {
            g.wait(2, || 1, move || c.load(Ordering::SeqCst))
                .await
                .is_some()
        });
        tokio::time::sleep(Duration::from_millis(50)).await;
        cancel.store(true, Ordering::SeqCst);
        assert!(!waiter.await.unwrap(), "cancelled: no slot");
        assert_eq!(gate.waiting(), 0);
    }

    #[tokio::test]
    async fn raising_the_limit_lets_the_waiting_job_start() {
        let gate = Arc::new(JobGate::default());
        let limit = Arc::new(std::sync::atomic::AtomicUsize::new(1));
        let _a = gate.wait(1, || 1, || false).await.unwrap();
        let l = Arc::clone(&limit);
        let g = Arc::clone(&gate);
        let b = tokio::spawn(async move {
            g.wait(2, move || l.load(Ordering::SeqCst), || false)
                .await
                .is_some()
        });
        tokio::time::sleep(Duration::from_millis(50)).await;
        limit.store(2, Ordering::SeqCst);
        assert!(
            tokio::time::timeout(Duration::from_secs(2), b)
                .await
                .unwrap()
                .unwrap()
        );
    }
}
