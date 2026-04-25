# 生命周期

生命周期告诉编译器如何检查引用在任何给定情况下是否存活足够长的时间以保持有效。例如，生命周期可以说"确保参数 'a' 和参数 'b' 存活同样长的时间，这样返回值才是有效的"。

生命周期只在借用（即引用）时需要，因为被复制或移动的参数在其作用域内是拥有的，不能在外部被引用。生命周期的意义在于，调用代码（例如函数）可以被检查以确保其参数是有效的。生命周期是对调用者的约束。

如果你想了解更多关于生命周期注解的内容，[lifetimekata](https://tfpk.github.io/lifetimekata/) 项目提供了与 Rustlings 类似风格的练习，但专门用于学习编写生命周期注解。

## 更多信息

- [生命周期（Rust By Example）](https://doc.rust-lang.org/stable/rust-by-example/scope/lifetime.html)
- [使用生命周期验证引用](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
