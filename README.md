# Rust 语言学习项目

这个项目是一个系统化的 Rust 语言学习资源，通过实际的代码示例来帮助学习 Rust 的各种概念和特性。

## 项目结构

```
rust-learning/
├── Cargo.toml          # 项目配置文件
├── README.md           # 项目说明（本文件）
├── src/
│   └── main.rs         # 主程序入口
└── examples/           # 学习示例目录
    └── basic_data_types.rs  # 基本数据类型示例
```

## 学习内容

### 1. 基本数据类型 (`examples/basic_data_types.rs`)

本示例详细介绍了 Rust 中的所有基本数据类型：

- **整数类型**：i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
- **浮点数类型**：f32, f64
- **布尔类型**：bool
- **字符类型**：char（支持 Unicode）
- **字符串类型**：&str 和 String
- **元组类型**：复合类型，可以包含不同类型的值
- **数组类型**：固定长度的相同类型元素集合

每个类型都包含：
- 声明和初始化示例
- 常用操作演示
- 实际使用场景
- 最佳实践建议

## 如何运行示例

### 运行基本数据类型示例

```bash
# 方法1：使用 cargo run 运行指定的二进制文件
cargo run --bin basic_data_types

# 方法2：编译并运行
cargo build --bin basic_data_types
./target/debug/basic_data_types
```

### 运行默认主程序

```bash
cargo run
```

## 学习建议

1. **逐一运行示例**：建议按顺序运行每个示例，仔细观察输出结果
2. **阅读源码**：每个示例文件都有详细的中文注释，建议仔细阅读
3. **动手修改**：尝试修改示例代码，观察不同参数和操作的效果
4. **实践练习**：基于示例创建自己的小程序来加深理解

## 开发环境要求

- Rust 1.70.0 或更高版本
- Cargo（通常随 Rust 一起安装）

## 安装 Rust

如果还没有安装 Rust，可以通过以下命令安装：

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

或访问 [官方网站](https://www.rust-lang.org/tools/install) 获取更多安装选项。

## 后续学习计划

这个项目将继续添加更多 Rust 学习示例，包括：

- [ ] 控制流（if/else, loop, while, for）
- [ ] 函数和方法
- [ ] 所有权和借用
- [ ] 结构体和枚举
- [ ] 错误处理
- [ ] 泛型和特征
- [ ] 模块系统
- [ ] 并发编程
- [ ] 标准库常用功能

## 贡献

欢迎提交 Issue 和 Pull Request 来改进这个学习项目！

## 许可证

本项目采用 MIT 许可证。