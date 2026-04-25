# 向量

向量（Vector）是 Rust 中最常用的数据结构之一。在其他编程语言中，它们通常被称为数组（Array），但由于 Rust 运行在较低的层次上，Rust 中的数组存储在栈上（这意味着它不能增长或缩小，且大小需要在编译时确定），而向量存储在堆上（没有这些限制）。

向量在书中属于较后面的章节，但我们认为它足够实用，值得提前介绍。稍后我们将讨论另一种有用的数据结构——哈希映射（HashMap）。

## 更多信息

- [使用向量存储值列表](https://doc.rust-lang.org/book/ch08-01-vectors.html)
- [`iter_mut`](https://doc.rust-lang.org/std/primitive.slice.html#method.iter_mut)
- [`map`](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.map)
