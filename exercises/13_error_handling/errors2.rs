// 假设我们正在编写一个游戏，玩家可以用代币购买物品。所有物品的价格
// 都是 5 个代币，而且每次购买都会收取 1 个代币的手续费。玩家会输入
// 想要购买的物品数量，`total_cost` 函数会计算总费用。由于玩家输入的数量
// 是字符串形式，我们得到的是一个字符串。他们可能输入了任何内容，而不仅仅是数字！
//
// 目前，这个函数完全没有处理错误情况。我们想要做的是：如果对一个
// 非数字字符串调用 `total_cost` 函数，该函数会返回一个 `ParseIntError`。
// 在这种情况下，我们希望立即从函数中返回该错误，而不是继续进行乘法和加法运算。
//
// 至少有两种正确的实现方式。但其中一种要简短得多！

use std::num::ParseIntError;

fn total_cost(item_quantity: &str) -> Result<i32, ParseIntError> {
    let processing_fee = 1;
    let cost_per_item = 5;

    // TODO: 按上面的描述处理错误情况。
    let qty = item_quantity.parse::<i32>();

    Ok(qty * cost_per_item + processing_fee)
}

fn main() {
    // 你可以在这里随意实验。
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::IntErrorKind;

    #[test]
    fn item_quantity_is_a_valid_number() {
        assert_eq!(total_cost("34"), Ok(171));
    }

    #[test]
    fn item_quantity_is_an_invalid_number() {
        assert_eq!(
            total_cost("beep boop").unwrap_err().kind(),
            &IntErrorKind::InvalidDigit,
        );
    }
}
