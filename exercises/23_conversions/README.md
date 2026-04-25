# 类型转换

Rust 提供了多种方式将给定类型的值转换为另一种类型。

最简单的类型转换形式是类型转换表达式，使用二元运算符 `as` 表示。例如，`println!("{}", 1 + 1.0);` 无法编译，因为 `1` 是整数而 `1.0` 是浮点数。然而，`println!("{}", 1 as f32 + 1.0)` 应该可以编译。练习 [`using_as`](using_as.rs) 尝试涵盖这部分内容。

Rust 还提供了在实现后可促进类型转换的特征。这些特征可以在 [`convert`](https://doc.rust-lang.org/std/convert/index.html) 模块中找到。
这些特征包括：

- `From` 和 `Into`，在 [`from_into`](from_into.rs) 中涵盖
- `TryFrom` 和 `TryInto`，在 [`try_from_into`](try_from_into.rs) 中涵盖
- `AsRef` 和 `AsMut`，在 [`as_ref_mut`](as_ref_mut.rs) 中涵盖

此外，`std::str` 模块提供了一个名为 [`FromStr`](https://doc.rust-lang.org/std/str/trait.FromStr.html) 的特征，它通过字符串上的 `parse` 方法帮助将字符串转换为目标类型。如果为给定类型 `Person` 正确实现了该特征，那么 `let p: Person = "Mark,20".parse().unwrap()` 应该既能编译又能运行而不会产生 panic。

这些应该是***标准库中***将数据转换为你所需类型的主要方式。

## 更多信息

这些内容在书中没有直接涵盖，但标准库有很好的文档说明。

- [类型转换](https://doc.rust-lang.org/std/convert/index.html)
- [`FromStr` 特征](https://doc.rust-lang.org/std/str/trait.FromStr.html)
