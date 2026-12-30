//! Threads. The compiler stops data races: shared data must be wrapped so that it is safe to share.

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

pub fn run() {
    // Run work on a thread and wait for its result with `join`
    let handle = thread::spawn(|| (1..=10).sum::<u32>());
    println!(
        "sum from a thread: {}",
        handle.join().expect("the thread panicked")
    );

    println!("shared counter: {}", count_with_threads(4, 1000));

    // Channels send values between threads
    let (sender, receiver) = mpsc::channel();
    for id in 0..3 {
        let sender = sender.clone();
        thread::spawn(move || sender.send(id * 10).expect("the receiver is gone"));
    }
    drop(sender);
    let mut received: Vec<i32> = receiver.iter().collect();
    received.sort();
    println!("received: {received:?}");
}

/// `Arc` shares ownership across threads, and `Mutex` allows one thread at a time to change the value.
pub fn count_with_threads(threads: usize, increments: usize) -> usize {
    let counter = Arc::new(Mutex::new(0));
    let handles: Vec<_> = (0..threads)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                for _ in 0..increments {
                    *counter.lock().expect("the lock is poisoned") += 1;
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().expect("a thread panicked");
    }
    *counter.lock().expect("the lock is poisoned")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_increment_from_every_thread_is_counted() {
        assert_eq!(count_with_threads(4, 1000), 4000);
    }
}
