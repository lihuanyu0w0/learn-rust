# Rust学习资源

这个目录包含了一系列Rust学习文件，按照数字序号排序，涵盖了Rust的核心概念和语法特性。

## 文件列表

1. **01_variables_and_data_types.rs** - 变量与数据类型
   - 变量声明与不可变性
   - 可变变量
   - 常量
   - 变量遮蔽
   - 基本数据类型（整数、浮点数、布尔值、字符）
   - 复合数据类型（元组、数组）

2. **02_functions_and_control_flow.rs** - 函数与控制流程
   - 函数定义
   - 函数参数
   - 函数返回值
   - if-else条件表达式
   - loop循环
   - while循环
   - for循环
   - match表达式

3. **03_ownership.rs** - 所有权系统
   - 所有权规则
   - 变量作用域
   - String类型的所有权转移
   - 克隆
   - 标量类型的复制
   - 所有权与函数
   - 引用与借用
   - 可变引用
   - 借用规则
   - 切片

4. **04_structs.rs** - 结构体
   - 具名字段结构体
   - 元组结构体
   - 单元结构体
   - 结构体实例化
   - 字段初始化简写
   - 结构体更新语法
   - 结构体方法
   - 关联函数
   - 多个impl块

5. **05_enums_and_pattern_matching.rs** - 枚举和模式匹配
   - 枚举定义
   - Option枚举
   - match表达式
   - match与Option结合
   - if let语法糖
   - 解构枚举值
   - 枚举的内部方法
   - 模式匹配的其他用法
   - 解构结构体

6. **06_collections.rs** - 常见集合
   - Vector
   - String
   - HashMap
   - HashSet
   - BTreeMap和BTreeSet

7. **07_packages_and_modules.rs** - 包和模块
   - 包、crate和模块的概念
   - 模块定义
   - 访问控制（pub关键字）
   - 路径导入
   - use语句
   - super关键字
   - as关键字
   - *通配符
   - 嵌套路径
   - 组织模块

8. **08_error_handling.rs** - 错误处理
   - panic宏
   - Result类型
   - 错误传播
   - 自定义错误类型
   - 错误转换
   - 错误处理策略

9. **09_generics.rs** - 泛型
   - 泛型结构体
   - 泛型枚举
   - 泛型函数
   - 泛型方法
   - 泛型约束
   - Trait Bounds
   - where子句

10. **10_traits.rs** - Trait
    - Trait定义
    - Trait实现
    - 默认实现
    - Trait作为参数
    - Trait作为返回类型
    - 派生Trait
    - 运算符Trait
    - Drop Trait
    - 关联类型
    - 继承其他Trait
    - 完全限定语法
    - 父Trait

11. **11_lifetimes.rs** - 生命周期
    - 生命周期标注语法
    - 函数中的生命周期
    - 生命周期省略规则
    - 结构体中的生命周期
    - 方法中的生命周期
    - 'static生命周期
    - 生命周期子类型
    - 生命周期与泛型、Trait的结合

## 如何使用

1. 确保已安装Rust工具链（rustc和cargo）
2. 进入项目目录：
   ```bash
   cd c:\Users\l1hua\Documents\trae_projects\learn-rust
   ```
3. 运行单个示例文件：
   ```bash
   rustc 01_variables_and_data_types.rs
   ./01_variables_and_data_types.exe
   ```
   或者使用cargo运行：
   ```bash
   cargo run --bin 01_variables_and_data_types
   ```

## 学习建议

1. 按照序号顺序学习，循序渐进
2. 阅读代码并尝试运行，观察输出
3. 修改代码，尝试不同的场景
4. 结合Rust官方文档一起学习

## 注意事项

- 这些文件是独立的示例，无需构建整个项目
- 代码中包含详细的注释和示例，帮助理解概念
- 某些示例中可能包含故意注释掉的错误代码，用于演示Rust的编译时检查

祝学习愉快！