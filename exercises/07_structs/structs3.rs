// 结构体可以包含数据，也可以拥有逻辑。在这个练习中，我们定义了
// `Fireworks` 结构体以及几个与之相关的函数。请将这些独立函数转换为
// 方法和关联函数，以便在代码中更清晰地表达这种关系。

#![deny(clippy::use_self)] // 练习使用 `Self` 类型

#[derive(Debug)]
struct Fireworks {
    rockets: usize,
}

// TODO: 将此函数转换为 `Fireworks` 的关联函数。
fn new_fireworks() -> Fireworks {
    Fireworks { rockets: 0 }
}

// TODO: 将此函数转换为 `Fireworks` 的方法。
fn add_rockets(fireworks: &mut Fireworks, rockets: usize) {
    fireworks.rockets += rockets
}

// TODO: 将此函数转换为 `Fireworks` 的方法。
fn start(fireworks: Fireworks) -> String {
    "🚀".repeat(fireworks.rockets)
}

fn main() {
    // 你可以在这里随意实验。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_some_fireworks() {
        let f = Fireworks::new();
        assert_eq!(f.start(), "");

        let mut f = Fireworks::new();
        f.add_rockets(3);
        assert_eq!(f.start(), "🚀🚀🚀");

        let mut f = Fireworks::new();
        f.add_rockets(7);
        // 最后一个测试中我们不使用方法语法，以确保 `start`
        // 函数获取了 fireworks 的所有权。
        assert_eq!(Fireworks::start(f), "🚀🚀🚀🚀🚀🚀🚀");
    }
}
