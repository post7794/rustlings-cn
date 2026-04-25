// 这个函数返回冰箱里还剩多少冰淇淋。如果在 22:00 之前（24 小时制），
// 则还剩 5 勺。到 22:00 时，有人把它吃光了，所以没有冰淇淋剩余（值为 0）。
// 如果 `hour_of_day` 大于 23，则返回 `None`。
fn maybe_ice_cream(hour_of_day: u16) -> Option<u16> {
    // TODO: 完成函数体。
}

fn main() {
    // 你可以在这里随意实验。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_value() {
        // TODO: 修复此测试。如何获取 Option 中包含的值？
        let ice_creams = maybe_ice_cream(12);

        assert_eq!(ice_creams, 5); // 不要修改这一行。
    }

    #[test]
    fn check_ice_cream() {
        assert_eq!(maybe_ice_cream(0), Some(5));
        assert_eq!(maybe_ice_cream(9), Some(5));
        assert_eq!(maybe_ice_cream(18), Some(5));
        assert_eq!(maybe_ice_cream(22), Some(0));
        assert_eq!(maybe_ice_cream(23), Some(0));
        assert_eq!(maybe_ice_cream(24), None);
        assert_eq!(maybe_ice_cream(25), None);
    }
}
