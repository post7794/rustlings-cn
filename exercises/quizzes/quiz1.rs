// 这是以下章节的小测验：
// - 变量
// - 函数
// - if 判断
//
// Mary 正在买苹果。苹果的价格计算如下：
// - 一个苹果的价格是 2 个 rustbucks。
// - 但是，如果 Mary 购买超过 40 个苹果，整个订单中每个苹果的价格降至 1 个 rustbuck！

// TODO: 编写一个函数，根据购买数量计算苹果订单的价格。
// fn calculate_price_of_apples(???) -> ??? { ??? }

fn main() {
    // 你可以在这里进行实验（可选）。
}

// 不要修改测试！
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verify_test() {
        assert_eq!(calculate_price_of_apples(35), 70);
        assert_eq!(calculate_price_of_apples(40), 80);
        assert_eq!(calculate_price_of_apples(41), 41);
        assert_eq!(calculate_price_of_apples(65), 65);
    }
}
