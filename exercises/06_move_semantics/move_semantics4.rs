fn main() {
    // 你可以在这里随意实验。
}

#[cfg(test)]
mod tests {
    // TODO: 仅通过重新排列测试中的代码行来修复编译错误。
    // 不要添加、修改或删除任何行。
    #[test]
    fn move_semantics4() {
        let mut x = Vec::new();
        let y = &mut x;
        let z = &mut x;
        y.push(42);
        z.push(13);
        assert_eq!(x, [42, 13]);
    }
}
