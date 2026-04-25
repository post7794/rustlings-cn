# 为 Rustlings 贡献

首先，感谢你抽出时间来贡献！ ❤️

## 快速参考

我想要……

- _报告一个 bug！_ ➡️ [提交 issue](#issues)
- _修复一个 bug！_ ➡️ [提交 pull request](#pull-requests)
- _实现一个新功能！_ ➡️ [先提交 issue 讨论，然后提交 pull request](#issues)
- _添加一个练习！_ ➡️ [阅读这里](#添加练习)
- _更新一个过时的练习！_ ➡️ [提交 pull request](#pull-requests)

## Issues

你可以[提交 issue](https://github.com/rust-lang/rustlings/issues/new)。
如果你在报告 bug，请附上以下命令的输出：

- `cargo --version`
- `rustlings --version`
- `ls -la`
- 你的操作系统名称和版本

## Pull Requests

欢迎提交 pull request，但除非是小且简单的改动，**请先提交 issue 讨论你的想法** 🙏🏼

提交 pull request 就像 fork 仓库然后提交你的改动一样简单。
如果你在这个过程中需要任何帮助或遇到任何 Git 相关问题，不要犹豫，寻求帮助 🤗

审查你的 pull request 可能需要一些时间。
请耐心等待 😇

更新练习时，请检查其答案是否也需要更新。

## 添加练习

- 将文件命名为 `exercises/yourTopic/yourTopicN.rs`。
- 确保放入一些有用的链接，并在 `exercises/yourTopic/README.md` 中链接到书中的相关章节。
- 在练习中，在需要用户修改的地方添加 `// TODO: …` 注释。
- 在 `solutions/yourTopic/yourTopicN.rs` 中添加答案，并附上解释性注释。
- 在 `rustlings-macros/info.toml` 文件中添加[练习的元数据](#练习元数据)。
- 确保你的练习可以通过 `rustlings run yourTopicN` 运行。
- [提交 pull request](#pull-requests)。

### 练习元数据

练习元数据应包含以下内容：

```toml
[[exercises]]
name = "yourTopicN"
dir = "yourTopic"
hint = """
你的练习的一个有用的（多行）提示。
包含指向书中某个章节或文档页面的链接。"""
```

如果你的练习不包含任何测试，请在元数据中添加 `test = false`。
但建议添加测试。
