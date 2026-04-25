// 本练习探索 `Cow`（Clone-On-Write，写时克隆）智能指针。
// 它可以封装并提供对借用数据的不可变访问，并在需要修改或所有权时
// 延迟克隆数据。该类型通过 `Borrow` trait 设计用于处理通用的借用数据。

use std::borrow::Cow;

fn abs_all(input: &mut Cow<[i32]>) {
    for ind in 0..input.len() {
        let value = input[ind];
        if value < 0 {
            // 如果尚未拥有所有权，则克隆为一个向量。
            input.to_mut()[ind] = -value;
        }
    }
}

fn main() {
    // 你可以在这里进行实验（可选）。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_mutation() {
        // 发生克隆是因为 `input` 需要被修改。
        let vec = vec![-1, 0, 1];
        let mut input = Cow::from(&vec);
        abs_all(&mut input);
        assert!(matches!(input, Cow::Owned(_)));
    }

    #[test]
    fn reference_no_mutation() {
        // 不发生克隆是因为 `input` 不需要被修改。
        let vec = vec![0, 1, 2];
        let mut input = Cow::from(&vec);
        abs_all(&mut input);
        // TODO: 将 `todo!()` 替换为 `Cow::Owned(_)` 或 `Cow::Borrowed(_)`。
        assert!(matches!(input, todo!()));
    }

    #[test]
    fn owned_no_mutation() {
        // 我们也可以不使用 `&` 直接传递 `vec`，这样 `Cow` 直接拥有它。
        // 在这种情况下，不会发生修改（所有数字已经是绝对值），
        // 因此也不会发生克隆。但结果仍然是拥有的，因为它从未被借用或修改。
        let vec = vec![0, 1, 2];
        let mut input = Cow::from(vec);
        abs_all(&mut input);
        // TODO: 将 `todo!()` 替换为 `Cow::Owned(_)` 或 `Cow::Borrowed(_)`。
        assert!(matches!(input, todo!()));
    }

    #[test]
    fn owned_mutation() {
        // 当然，如果确实发生了修改（并非所有数字都是绝对值），
        // 情况也是如此。在这种情况下，`abs_all` 函数中对 `to_mut()`
        // 的调用返回的是与之前相同数据的引用。
        let vec = vec![-1, 0, 1];
        let mut input = Cow::from(vec);
        abs_all(&mut input);
        // TODO: 将 `todo!()` 替换为 `Cow::Owned(_)` 或 `Cow::Borrowed(_)`。
        assert!(matches!(input, todo!()));
    }
}
