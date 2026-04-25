// 这个程序尝试使用前一个练习中 `total_cost` 函数的完整版本。
// 但它不能正常工作！为什么？我们应该怎么修复？

use std::num::ParseIntError;

// 不要修改此函数。
fn total_cost(item_quantity: &str) -> Result<i32, ParseIntError> {
    let processing_fee = 1;
    let cost_per_item = 5;
    let qty = item_quantity.parse::<i32>()?;

    Ok(qty * cost_per_item + processing_fee)
}

// TODO: 通过修改 `main` 函数的签名和函数体来修复编译错误。
fn main() {
    let mut tokens = 100;
    let pretend_user_input = "8";

    // 不要修改这一行。
    let cost = total_cost(pretend_user_input)?;

    if cost > tokens {
        println!("你买不起那么多！");
    } else {
        tokens -= cost;
        println!("你现在有 {tokens} 个代币。");
    }
}
