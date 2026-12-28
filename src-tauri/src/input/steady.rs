//! Something the system tells of as it changes (K131 the music, K100 the microphone), once it has held for a while.
//! Nothing polls: the thread sleeps until a change, or until a new state has held long enough.
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// What changed, from the system's threads.
pub enum Changed {
    /// The apps or devices: the new ones need watching.
    List,
    /// One of them started or stopped.
    State,
}

pub trait Watched {
    /// Listens to what is new.
    fn watch_new(&mut self);
    fn on(&self) -> bool;
}

/// From the state `on`: sleeps until the system tells of a change; `flipped` gets each state that held for `on_after` or `off_after`.
pub fn follow(mut on: bool, on_after: Duration, off_after: Duration, rx: &Receiver<Changed>, source: &mut impl Watched, mut flipped: impl FnMut(bool)) {
    let mut since: Option<Instant> = None;
    loop {
        let now = source.on();
        if now == on {
            since = None;
        }
        let got = if now == on {
            rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
        } else {
            let due = *since.get_or_insert_with(Instant::now) + if now { on_after } else { off_after };
            rx.recv_timeout(due.saturating_duration_since(Instant::now()))
        };
        match got {
            Ok(change) => {
                // One look at the list for all that came together.
                if std::iter::once(change).chain(rx.try_iter()).fold(false, |list, c| list | matches!(c, Changed::List)) {
                    source.watch_new();
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                on = now;
                flipped(on);
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc::channel, Arc};

    struct Fake(Arc<AtomicBool>);

    impl Watched for Fake {
        fn watch_new(&mut self) {}
        fn on(&self) -> bool {
            self.0.load(Ordering::SeqCst)
        }
    }

    #[test]
    fn a_state_counts_once_it_holds() {
        let (tx, rx) = channel();
        let sound = Arc::new(AtomicBool::new(false));
        let mut source = Fake(sound.clone());
        let (out, flips) = channel();
        let (on_after, off_after) = (Duration::from_millis(200), Duration::from_millis(500));
        let t = std::thread::spawn(move || follow(false, on_after, off_after, &rx, &mut source, |on| out.send(on).unwrap()));
        let play = |on: bool, ms: u64| {
            sound.store(on, Ordering::SeqCst);
            tx.send(Changed::State).unwrap();
            std::thread::sleep(Duration::from_millis(ms));
            flips.try_iter().collect::<Vec<_>>()
        };
        assert!(play(true, 40).is_empty(), "a blip");
        assert!(play(false, 600).is_empty());
        assert_eq!(play(true, 600), [true]);
        assert!(play(false, 100).is_empty(), "a gap");
        assert!(play(true, 600).is_empty());
        assert_eq!(play(false, 1000), [false]);
        drop(tx);
        t.join().unwrap();
    }
}
