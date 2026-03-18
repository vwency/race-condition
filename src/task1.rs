use std::sync::{Arc, Mutex};
use std::thread;

pub struct PlayerScore {
    total_score: i64,
}

impl PlayerScore {
    pub fn new() -> Self {
        PlayerScore { total_score: 0 }
    }

    pub fn add_score(&mut self, points: i64) {
        self.total_score += points;
    }

    pub fn get_total(&self) -> i64 {
        self.total_score
    }
}

pub fn run_unsafe() -> i64 {
    use std::sync::atomic::{AtomicI64, Ordering};

    let score = Arc::new(AtomicI64::new(0));
    let mut handles = vec![];

    for _ in 0..15 {
        let score_clone = Arc::clone(&score);
        let handle = thread::spawn(move || {
            for _ in 0..3000 {
                let current = score_clone.load(Ordering::Relaxed);
                thread::yield_now();
                score_clone.store(current + 10, Ordering::Relaxed);
            }
        });
        handles.push(handle);
    }

    for h in handles {
        h.join().unwrap();
    }

    score.load(Ordering::Relaxed)
}

pub fn run_safe() -> i64 {
    let score = Arc::new(Mutex::new(PlayerScore::new()));
    let mut handles = vec![];

    for _ in 0..15 {
        let score_clone = Arc::clone(&score);
        let handle = thread::spawn(move || {
            for _ in 0..3000 {
                let mut s = score_clone.lock().unwrap();
                s.add_score(10);
            }
        });
        handles.push(handle);
    }

    for h in handles {
        h.join().unwrap();
    }

    score.lock().unwrap().get_total()
}
