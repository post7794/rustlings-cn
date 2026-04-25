fn main() {
    // 你可以在这里随意实验。
}

#[cfg(test)]
mod tests {
    #[test]
    fn indexing_tuple() {
        let numbers = (1, 2, 3);

        // TODO: 使用元组索引来访问 `numbers` 的第二个元素，
        // 并将其赋值给名为 `second` 的变量。
        // let second = ???;

        assert_eq!(second, 2, "这不是元组中的第二个数字！");
    }
}
