# Option 类型

Option 类型表示一个可选值：每个 Option 要么是 `Some` 并包含一个值，要么是 `None` 且不包含值。
Option 类型在 Rust 代码中非常常见，它有许多用途：

- 初始值
- 在整个输入范围内并非都有定义的函数的返回值（偏函数）
- 用于报告简单错误的返回值，其中 `None` 表示出错
- 可选的结构体字段
- 可以被借出或"取走"的结构体字段
- 可选的函数参数
- 可空指针
- 在复杂情况下交换值

## 更多信息

- [Option 枚举格式](https://doc.rust-lang.org/book/ch10-01-syntax.html#in-enum-definitions)
- [Option 模块文档](https://doc.rust-lang.org/std/option/)
- [Option 枚举文档](https://doc.rust-lang.org/std/option/enum.Option.html)
- [if let](https://doc.rust-lang.org/rust-by-example/flow_control/if_let.html)
- [while let](https://doc.rust-lang.org/rust-by-example/flow_control/while_let.html)
