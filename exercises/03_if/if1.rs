fn bigger(a: i32, b: i32) -> i32 {
    // TODO: 完成这个函数，返回较大的那个数！
    // 如果两个数相等，返回任意一个都可以。
    // 不要使用：
    // - 额外的函数调用
    // - 额外的变量
}

fn main() {
    // 你可以在这里随意实验。
}

// 现在不用管这个 :)
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_is_bigger_than_eight() {
        assert_eq!(10, bigger(10, 8));
    }

    #[test]
    fn fortytwo_is_bigger_than_thirtytwo() {
        assert_eq!(42, bigger(32, 42));
    }

    #[test]
    fn equal_numbers() {
        assert_eq!(42, bigger(42, 42));
    }
}
