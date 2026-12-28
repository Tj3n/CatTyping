//! Something the system tells of as it changes (K131 the music, K100 the microphone), once it has held for a while.
//! Nothing polls: the thread sleeps until a change, or until a new state has held long enough.
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// What changed, from the system's threads.
#[derive(Clone, Copy)]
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
/// Until `wanted` says no: whoever turns it off sends a change too.
pub fn follow(mut on: bool, on_after: Duration, off_after: Duration, rx: &Receiver<Changed>, source: &mut impl Watched, wanted: impl Fn() -> bool, mut flipped: impl FnMut(bool)) {
    let mut since: Option<Instant> = None;
    while wanted() {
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

/// A state from `follow_while`.
#[derive(Debug, PartialEq)]
pub enum Told {
    /// As it was when the following began, or off when it ended.
    Is(bool),
    /// It changed and held.
    Became(bool),
}

/// `follow` while `wanted`. While not, there is no source, so nothing is listened to.
pub fn follow_while<S: Watched>(wanted: impl Fn() -> bool, open: impl Fn() -> Option<S>, on_after: Duration, off_after: Duration, rx: &Receiver<Changed>, mut tell: impl FnMut(Told)) {
    loop {
        if let Some(mut source) = wanted().then(&open).flatten() {
            source.watch_new();
            let on = source.on();
            tell(Told::Is(on));
            follow(on, on_after, off_after, rx, &mut source, &wanted, |on| tell(Told::Became(on)));
            drop(source);
            tell(Told::Is(false));
        } else if rx.recv().is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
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
        let t = std::thread::spawn(move || follow(false, on_after, off_after, &rx, &mut source, || true, |on| out.send(on).unwrap()));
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

    /// One that counts how many of it there are.
    struct Counted(Fake, Arc<AtomicUsize>);

    impl Watched for Counted {
        fn watch_new(&mut self) {}
        fn on(&self) -> bool {
            self.0.on()
        }
    }

    impl Drop for Counted {
        fn drop(&mut self) {
            self.1.fetch_sub(1, Ordering::SeqCst);
        }
    }

    /// K132: the switch. Off, there is no source at all; what already plays when it goes on is no start.
    #[test]
    fn nothing_is_open_while_it_is_not_wanted() {
        let (tx, rx) = channel();
        let (sound, wanted, open) = (Arc::new(AtomicBool::new(true)), Arc::new(AtomicBool::new(false)), Arc::new(AtomicUsize::new(0)));
        let (out, told) = channel();
        let t = std::thread::spawn({
            let (sound, wanted, open) = (sound.clone(), wanted.clone(), open.clone());
            move || {
                let source = || {
                    open.fetch_add(1, Ordering::SeqCst);
                    Some(Counted(Fake(sound.clone()), open.clone()))
                };
                let ms = Duration::from_millis;
                follow_while(|| wanted.load(Ordering::SeqCst), source, ms(20), ms(20), &rx, |s| out.send(s).unwrap());
            }
        });
        let next = || told.recv_timeout(Duration::from_secs(5)).unwrap();
        let switch = |on: bool| {
            wanted.store(on, Ordering::SeqCst);
            tx.send(Changed::State).unwrap();
        };
        tx.send(Changed::State).unwrap();
        assert!(told.recv_timeout(Duration::from_millis(100)).is_err() && open.load(Ordering::SeqCst) == 0);
        for _ in 0..3 {
            switch(true);
            assert_eq!((next(), open.load(Ordering::SeqCst)), (Told::Is(true), 1));
            switch(false);
            assert_eq!((next(), open.load(Ordering::SeqCst)), (Told::Is(false), 0));
        }
        sound.store(false, Ordering::SeqCst);
        switch(true);
        assert_eq!(next(), Told::Is(false));
        sound.store(true, Ordering::SeqCst);
        tx.send(Changed::State).unwrap();
        assert_eq!(next(), Told::Became(true));
        switch(false);
        assert_eq!((next(), open.load(Ordering::SeqCst)), (Told::Is(false), 0));
        drop(tx);
        t.join().unwrap();
    }
}
