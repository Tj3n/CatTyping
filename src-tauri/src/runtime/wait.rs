//! The cat thread's wait for its next message or frame. Windows ends a wait on a channel on its 15.6 ms clock tick
//! (std's `recv_timeout` waits whole milliseconds, which the tick rounds up), which held Unlimited near 64 fps and made
//! 60 alternate 15.6 and 31.2 ms frames: there the last 17 ms of a wait are slept on std's high-resolution timer
//! (Windows 10 1803+), and a message that came meanwhile is read after it.
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::time::{Duration, Instant};

/// More than one clock tick: the coarse wait ends before the frame is due.
const TICK_MARGIN: Duration = Duration::from_millis(17);

/// The next message, or a timeout when `wait` is over.
// shortcut: on Windows a message that comes in a wait's last 17 ms (all of a 60 fps one) is read when the frame is due,
// `Msg::Hits` included, so at most one frame late; a high-resolution waitable timer waited on with the channel's
// event if that ever shows.
pub(super) fn recv<T>(rx: &Receiver<T>, wait: Duration) -> Result<T, RecvTimeoutError> {
    if cfg!(windows) {
        recv_precise(rx, wait)
    } else {
        rx.recv_timeout(wait)
    }
}

fn recv_precise<T>(rx: &Receiver<T>, wait: Duration) -> Result<T, RecvTimeoutError> {
    let Some(deadline) = Instant::now().checked_add(wait) else { return rx.recv_timeout(wait) };
    if let Some(coarse) = wait.checked_sub(TICK_MARGIN) {
        match rx.recv_timeout(coarse) {
            Err(RecvTimeoutError::Timeout) => {}
            got => return got,
        }
    }
    std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
    rx.try_recv().map_err(|e| match e {
        TryRecvError::Empty => RecvTimeoutError::Timeout,
        TryRecvError::Disconnected => RecvTimeoutError::Disconnected,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    /// Frames 20 ms apart take 20 ms, not the two 15.6 ms ticks (31.2 ms) a plain wait takes on Windows; messages
    /// still end a wait at once, or are read when it is over. A loaded machine (tests run in parallel) only makes
    /// waits longer, so the fastest of five is checked: with the tick, every one takes 31.2 ms. Only on Windows, the
    /// one platform that waits this way: macOS's timer slack can add 8 ms to a sleep.
    #[test]
    fn waits_end_when_due_and_keep_messages() {
        let (tx, rx) = channel();
        let took: Vec<Duration> = (0..5)
            .map(|_| {
                let start = Instant::now();
                assert_eq!(recv_precise(&rx, Duration::from_millis(20)), Err(RecvTimeoutError::Timeout));
                start.elapsed()
            })
            .collect();
        let fastest = *took.iter().min().unwrap();
        assert!(fastest >= Duration::from_millis(20) && (cfg!(not(windows)) || fastest < Duration::from_millis(26)), "waits of 20 ms took {took:?}");
        let sender = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(10));
            tx.send(1).unwrap();
            tx.send(2).unwrap();
        });
        let start = Instant::now();
        assert_eq!(recv_precise(&rx, Duration::from_secs(5)), Ok(1), "a message ends a long wait");
        assert!(start.elapsed() < Duration::from_secs(1));
        sender.join().unwrap();
        assert_eq!(recv_precise(&rx, Duration::from_millis(5)), Ok(2), "one that came during the sleep is read after it");
        assert_eq!(recv_precise(&rx, Duration::from_millis(5)), Err(RecvTimeoutError::Disconnected));
    }
}
