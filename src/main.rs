use race_condition::task1;
use race_condition::task2;

fn main() {
    let expected = 15 * 3000 * 10;

    println!("Ожидаемый результат: {}", expected);

    let unsafe_result = task1::run_unsafe();
    println!(
        "Некорректный результат (race condition): {} | Потеряно баллов: {}",
        unsafe_result,
        expected - unsafe_result
    );

    let safe_result = task1::run_safe();
    println!(
        "Корректный результат (Mutex): {} | Верно: {}",
        safe_result,
        safe_result == expected
    );

    println!();
    println!("--- Планировщик уведомлений ---");
    task2::run();
}
