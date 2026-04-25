// 需要定义一个以哈希 map 形式表示的水果篮子。键代表水果的名称，
// 值代表该种类水果在篮子中的数量。你需要在篮子中放入至少 3 种不同
// 的水果（例如苹果、香蕉、芒果），且所有水果的总数至少为 5 个。

use std::collections::HashMap;

fn fruit_basket() -> HashMap<String, u32> {
    // TODO: 声明哈希 map。
    // let mut basket =

    // 已经为你准备了两根香蕉 :)
    basket.insert(String::from("banana"), 2);

    // TODO: 在篮子中放入更多水果。

    basket
}

fn main() {
    // 你可以在这里随意实验。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_least_three_types_of_fruits() {
        let basket = fruit_basket();
        assert!(basket.len() >= 3);
    }

    #[test]
    fn at_least_five_fruits() {
        let basket = fruit_basket();
        assert!(basket.values().sum::<u32>() >= 5);
    }
}
