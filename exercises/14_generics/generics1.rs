// `Vec<T>` 是对类型 `T` 泛型的。在大多数情况下，编译器能够推断出 `T`，
// 例如在向向量中推入一个具体类型的值之后。但在这个练习中，编译器需要通过
// 类型标注来获得一些帮助。

fn main() {
    // TODO: 通过标注向量 `Vec<T>` 的类型来修复编译错误。选择 `T` 为
    // 某种可以从 `u8` 和 `i8` 创建的整数类型。
    let mut numbers = Vec::new();

    // 不要修改下面的代码。
    let n1: u8 = 42;
    numbers.push(n1.into());
    let n2: i8 = -1;
    numbers.push(n2.into());

    println!("{numbers:?}");
}
