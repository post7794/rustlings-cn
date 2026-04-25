// 本练习是 `errors4` 练习的改进版本。它使用了一些课程后面才会讲到的概念，
// 比如 `Box` 和 `From` trait。现在不需要深入理解它们，但你可以提前阅读。
// 暂时把 `Box<dyn ???>` 类型理解为"我想要任何能做 ??? 的类型"。
//
// 简而言之，这种 Box 的用法适用于当你想拥有一个值，且只关心它实现了某个
// 特定 trait 的情况。为此，`Box` 被声明为 `Box<dyn Trait>` 类型，其中
// `Trait` 是编译器在该上下文中使用任何值时查找的 trait。在本练习中，该上下文
// 是 `Result` 中可以返回的潜在错误。

use std::error::Error;
use std::fmt;

#[derive(PartialEq, Debug)]
enum CreationError {
    Negative,
    Zero,
}

// 这是必需的，以便 `CreationError` 可以实现 `Error`。
impl fmt::Display for CreationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let description = match *self {
            CreationError::Negative => "number is negative",
            CreationError::Zero => "number is zero",
        };
        f.write_str(description)
    }
}

impl Error for CreationError {}

#[derive(PartialEq, Debug)]
struct PositiveNonzeroInteger(u64);

impl PositiveNonzeroInteger {
    fn new(value: i64) -> Result<PositiveNonzeroInteger, CreationError> {
        match value {
            x if x < 0 => Err(CreationError::Negative),
            0 => Err(CreationError::Zero),
            x => Ok(PositiveNonzeroInteger(x as u64)),
        }
    }
}

// TODO: 添加正确的返回类型 `Result<(), Box<dyn ???>>`。我们可以用什么来
// 描述这两种错误？有没有一个两种错误都实现了的 trait？
fn main() {
    let pretend_user_input = "42";
    let x: i64 = pretend_user_input.parse()?;
    println!("output={:?}", PositiveNonzeroInteger::new(x)?);
    Ok(())
}
