// 在本练习中，我们有一个名为 `numbers` 的 `Vec<u32>`，其值范围为 0 到 99。
// 我们希望在 8 个不同的线程中同时使用这组数字。每个线程将计算每隔 8 个
// 值的总和（带偏移量）。
//
// 第一个线程（偏移量 0）将计算 0, 8, 16, …
// 第二个线程（偏移量 1）将计算 1, 9, 17, …
// 第三个线程（偏移量 2）将计算 2, 10, 18, …
// …
// 第八个线程（偏移量 7）将计算 7, 15, 23, …
//
// 每个线程应该拥有一个指向数字向量的引用计数指针。
// 但 `Rc` 不是线程安全的，因此我们需要使用 `Arc`。
//
// 不必关注线程是如何创建和等待的。我们将在后面的线程练习中实践。

// 不要修改下面的代码行。
#![forbid(unused_imports)]
use std::{sync::Arc, thread};

fn main() {
    let numbers: Vec<_> = (0..100u32).collect();

    // TODO: 使用 `Arc` 定义 `shared_numbers`。
    // let shared_numbers = ???;

    let mut join_handles = Vec::new();

    for offset in 0..8 {
        // TODO: 使用 `shared_numbers` 定义 `child_numbers`。
        // let child_numbers = ???;

        let handle = thread::spawn(move || {
            let sum: u32 = child_numbers.iter().filter(|&&n| n % 8 == offset).sum();
            println!("偏移量 {offset} 的总和是 {sum}");
        });

        join_handles.push(handle);
    }

    for handle in join_handles.into_iter() {
        handle.join().unwrap();
    }
}
