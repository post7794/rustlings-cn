# Rustlings 中文版 🦀

[Rustlings](https://github.com/rust-lang/rustlings) 的**完整中文翻译**，通过小练习让你熟悉 [Rust](https://www.rust-lang.org) 代码的阅读和编写。

## 关于本项目

本项目是 [rust-lang/rustlings](https://github.com/rust-lang/rustlings)（v6.5.0）的中文翻译版本，翻译了以下全部内容：

- 94 个练习文件的 TODO 注释、概念说明和输出文本
- 82 个提示信息（hint）+ 欢迎消息和完成消息
- 26 个分类说明文档（README）
- 程序界面的全部中文化（命令行帮助、交互提示、进度条、列表界面等）

## 原项目信息

- **原作者**: Carol (Nichols || Goulding), Mo Bitar, Liv 等
- **原仓库**: [https://github.com/rust-lang/rustlings](https://github.com/rust-lang/rustlings)
- **许可证**: MIT License（见 [LICENSE](./LICENSE)）

## 安装与使用

### 前提条件

- [Rust](https://www.rust-lang.org/tools/install)（rustup）
- Cargo
- C 编译器（`gcc`）—— Arch: `pacman -S gcc`，Ubuntu/Debian: `apt install build-essential`

### 安装步骤

```bash
# 克隆仓库
git clone https://github.com/post7794/rustlings-cn.git
cd rustlings-cn

# 编译并安装到系统路径
cargo install --path .

# 在一个新的目录中初始化练习
mkdir ~/rustlings && cd ~/rustlings
rustlings init

# 开始练习
cd rustlings
rustlings
```

> **注意**：不要在克隆的仓库目录内运行 `rustlings init`，请在一个单独的空目录中执行初始化。

### 交互操作

| 按键 | 功能 |
|------|------|
| `n` | 下一个练习 |
| `h` | 显示提示 |
| `l` | 练习列表 |
| `r` | 重新运行当前练习 |
| `x` | 重置当前练习 |
| `c` | 检查所有练习 |
| `q` | 退出 |

## 许可证

本项目基于 MIT 许可证开源。原项目版权归属原作者（见 [LICENSE](./LICENSE)）。
