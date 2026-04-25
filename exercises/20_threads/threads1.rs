// 本程序创建多个线程，每个线程至少运行 250ms，并返回其完成所花费的时间。
// 程序应等待所有创建的线程完成，并将它们的返回值收集到一个向量中。

use std::{
    thread,
    time::{Duration, Instant},
};

fn main() {
    let mut handles = Vec::new();
    for i in 0..10 {
        let handle = thread::spawn(move || {
            let start = Instant::now();
            thread::sleep(Duration::from_millis(250));
            println!("线程 {i} 完成");
            start.elapsed().as_millis()
        });
        handles.push(handle);
    }

    let mut results = Vec::new();
    for handle in handles {
        // TODO: 将所有线程的结果收集到 `results` 向量中。
        // 使用 `thread::spawn` 返回的 `JoinHandle` 结构体。
    }

    if results.len() != 10 {
        panic!("糟糕！某些线程还没完成！");
    }

    println!();
    for (i, result) in results.into_iter().enumerate() {
        println!("线程 {i} 耗时 {result}ms");
    }
}
