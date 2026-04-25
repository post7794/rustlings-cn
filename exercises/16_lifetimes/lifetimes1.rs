// Rust 编译器需要知道如何检查提供的引用是否有效，
// 以便在引用可能在使用前超出作用域时提醒程序员。
// 请记住，引用是借用，并不拥有自己的数据。
// 如果引用的所有者超出作用域会怎样呢？

// TODO: 更新函数签名来修复编译错误。
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    // 你可以在这里进行实验（可选）。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest() {
        assert_eq!(longest("abcd", "123"), "abcd");
        assert_eq!(longest("abc", "1234"), "1234");
    }
}
