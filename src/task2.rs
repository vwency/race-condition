use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::Duration;

pub fn run() {
    let ping_count = Arc::new(AtomicU32::new(0));
    let ping_count_clone = Arc::clone(&ping_count);

    let ping_handle = thread::spawn(move || {
        loop {
            thread::sleep(Duration::from_secs(2));
            let count = ping_count_clone.fetch_add(1, Ordering::SeqCst) + 1;
            println!("Пинг");
            if count >= 5 {
                println!("Пинг-задача выполнена 5 раз — остановлена");
                break;
            }
        }
    });

    let timeout_handle = thread::spawn(|| {
        thread::sleep(Duration::from_secs(7));
        println!("Время вышло");
    });

    ping_handle.join().unwrap();
    timeout_handle.join().unwrap();
}
