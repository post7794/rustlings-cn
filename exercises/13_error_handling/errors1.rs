// TODO: 如果传入空字符串，此函数拒绝生成要打印在名牌上的文本。
// 如果能解释问题所在而不是仅仅返回 `None`，那就更好了。幸好，Rust 有一种
// 类似 `Option` 的构造，可以用来表达错误条件。将函数签名和函数体改为
// 返回 `Result<String, String>` 而不是 `Option<String>`。
fn generate_nametag_text(name: String) -> Option<String> {
    if name.is_empty() {
        // 不允许空名字
        None
    } else {
        Some(format!("Hi! My name is {name}"))
    }
}

fn main() {
    // 你可以在这里随意实验。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_nametag_text_for_a_nonempty_name() {
        assert_eq!(
            generate_nametag_text("Beyoncé".to_string()).as_deref(),
            Ok("Hi! My name is Beyoncé"),
        );
    }

    #[test]
    fn explains_why_generating_nametag_text_fails() {
        assert_eq!(
            generate_nametag_text(String::new())
                .as_ref()
                .map_err(|e| e.as_str()),
            Err("Empty names aren't allowed"),
        );
    }
}
