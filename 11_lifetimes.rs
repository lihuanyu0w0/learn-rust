// 11_lifetimes.rs - Rust生命周期

// 1. 生命周期标注语法
// 生命周期参数使用撇号（'）开头，通常使用小写字母
// 常见的生命周期参数名：'a, 'b, 'c, 'static等

// 2. 函数中的生命周期
// 下面是一个简单的例子，展示生命周期注解的基本用法
// longest函数返回两个字符串切片中较长的一个
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// 3. 生命周期标注的意义
// 生命周期参数告诉Rust，所有参数的引用和返回值的引用至少要与'a一样长
// 这样Rust就能在编译时确保引用的有效性

// 4. 函数签名中的生命周期
// 以下是一些生命周期标注的例子
fn one_lifetime<'a>(x: &'a str) -> &'a str {
    x
}

// 不同参数可以有不同的生命周期
fn different_lifetimes<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    // 返回值的生命周期与x相同
    x
}

// 5. 结构体中的生命周期
// 当结构体包含引用时，需要为结构体定义生命周期参数
struct ImportantExcerpt<'a> {
    part: &'a str,
}

// 6. 为包含生命周期的结构体实现方法
impl<'a> ImportantExcerpt<'a> {
    // 方法中可以使用结构体的生命周期
    fn level(&self) -> i32 {
        3
    }
    
    // 方法可以定义自己的生命周期参数
    fn announce_and_return_part<'b>(&'a self, announcement: &'b str) -> &'a str {
        println!("Attention please: {}", announcement);
        self.part
    }
    
    // 这里的生命周期省略规则：self的生命周期被自动赋给返回值
    fn return_part(&self) -> &str {
        self.part
    }
}

// 7. 生命周期省略规则
// Rust编译器有三条生命周期省略规则，可以在某些情况下不显式标注生命周期
// 规则1: 每个引用参数都有自己的生命周期参数
// 规则2: 如果只有一个输入生命周期参数，那么它被赋予所有输出生命周期参数
// 规则3: 如果方法有多个输入生命周期参数，且其中一个是&self或&mut self，则self的生命周期被赋予所有输出生命周期参数

// 8. static生命周期
// 'static是一个特殊的生命周期，表示整个程序的持续时间
// 字符串字面量默认具有'static生命周期

// 9. 泛型参数、Trait约束与生命周期结合
fn longest_with_an_announcement<'a, T>(
    x: &'a str,
    y: &'a str,
    ann: T,
) -> &'a str
where
    T: std::fmt::Display,
{
    println!("公告: {}", ann);
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// 10. 生命周期参数的子类型关系
// 生命周期'a: 'b表示'a的生命周期至少与'b一样长
// 这在处理嵌套引用或复杂结构时很有用

// 11. 生命周期边界（Lifetime Bounds）
struct NamedBorrowed<'a> {
    name: &'a str,
}

impl<'a> NamedBorrowed<'a> {
    // 这里的'a: 'b表示'a的生命周期至少与'b一样长
    fn new_borrowed<'b>(&'a self) -> NamedBorrowed<'b>
    where
        'a: 'b,
    {
        NamedBorrowed { name: &self.name[..2] }
    }
}

// 12. 生命周期与Trait
// Trait可以定义生命周期参数
// 下面是一个简单的例子
pub trait Parser<'a> {
    fn parse(&mut self, input: &'a str) -> Result<(), &'static str>;
}

// 13. 生命周期和闭包
// 闭包也可以有生命周期参数
// 但在实际使用中，编译器通常能自动推断

fn main() {
    println!("Rust生命周期示例");
    
    // 1. 基本生命周期示例
    println!("\n1. 基本生命周期示例:");
    let string1 = String::from("long string is long");
    let string2 = String::from("xyz");
    let result;
    {
        // string3的生命周期比result短，所以不能赋值给result
        // 让我们使用string1和string2，它们的生命周期与result相同
    }
    result = longest(string1.as_str(), string2.as_str());
    println!("较长的字符串是: {}", result);
    
    // 2. 结构体中的生命周期
    println!("\n2. 结构体中的生命周期:");
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.'");
    let i = ImportantExcerpt {
        part: first_sentence,
    };
    println!("重要摘录: {}", i.part);
    
    // 3. 结构体方法与生命周期
    println!("\n3. 结构体方法与生命周期:");
    println!("摘录级别: {}", i.level());
    let announcement = String::from("请注意!");
    let part = i.announce_and_return_part(&announcement);
    println!("返回的部分: {}", part);
    println!("使用生命周期省略规则返回的部分: {}", i.return_part());
    
    // 4. static生命周期
    println!("\n4. static生命周期:");
    let s: &'static str = "我在整个程序生命周期内都存在";
    println!("静态字符串: {}", s);
    
    // 5. 泛型参数、Trait约束与生命周期结合
    println!("\n5. 泛型参数、Trait约束与生命周期结合:");
    let announcement = String::from("重要新闻!");
    let longest_string = longest_with_an_announcement(
        string1.as_str(),
        string2.as_str(),
        announcement,
    );
    println!("带公告的最长字符串: {}", longest_string);
    
    // 6. 生命周期子类型关系
    println!("\n6. 生命周期子类型关系:");
    let named = NamedBorrowed { name: "hello" };
    let borrowed = named.new_borrowed();
    println!("借用的名称: {}", borrowed.name);
    
    // 7. 生命周期省略规则示例
    println!("\n7. 生命周期省略规则示例:");
    // 下面的函数遵循生命周期省略规则
    // 规则1和2: 只有一个输入生命周期，所以它被赋予输出生命周期
    println!("一个生命周期参数示例: {}", one_lifetime("test"));
    
    // 8. 生命周期的实际应用
    println!("\n8. 生命周期的实际应用:");
    // 生命周期主要用于防止悬空引用
    // 例如，下面的代码在编译时会报错
    // let r;
    // {
    //     let x = 5;
    //     r = &x; // 错误：x的生命周期短于r
    // }
    // println!("r: {}", r);
    // 这段代码展示了生命周期检查的重要性
    
    // 9. 总结
    println!("\n9. 生命周期总结:");
    println!("- 生命周期是Rust防止悬空引用的机制");
    println!("- 生命周期标注不会改变引用的实际生命周期");
    println!("- 它们只是告诉编译器如何验证引用的有效性");
    println!("- 生命周期省略规则允许在常见情况下省略标注");
    println!("- 'static生命周期表示引用在整个程序运行期间有效");
}

/*
Rust生命周期总结:

1. 生命周期的概念：
   - 生命周期是引用保持有效的作用域
   - 主要用于避免悬空引用，确保引用总是指向有效的数据
   - 生命周期是编译时的概念，不会影响运行时行为

2. 生命周期标注语法：
   - 使用撇号（'）开头：'a, 'b, 'static等
   - 生命周期参数放置在泛型参数之后
   - 函数签名中，在参数和返回类型前添加生命周期标注

3. 生命周期省略规则：
   - 规则1：每个引用参数都有自己的生命周期参数
   - 规则2：如果只有一个输入生命周期参数，那么它被赋予所有输出生命周期参数
   - 规则3：如果方法有多个输入生命周期参数，且其中一个是&self或&mut self，则self的生命周期被赋予所有输出生命周期参数

4. 结构体中的生命周期：
   - 当结构体包含引用时，必须为结构体定义生命周期参数
   - 结构体的生命周期参数应用于结构体的所有字段

5. 方法中的生命周期：
   - 实现方法时必须重复结构体的生命周期参数
   - 方法可以定义自己的生命周期参数
   - 方法中的生命周期省略规则更为宽松

6. 'static生命周期：
   - 表示整个程序的持续时间
   - 字符串字面量默认具有'static生命周期
   - 使用时需谨慎，确保数据确实需要在整个程序期间存在

7. 生命周期子类型：
   - 'a: 'b表示'a的生命周期至少与'b一样长
   - 用于处理复杂的引用关系

8. 生命周期与泛型、Trait的结合：
   - 泛型、Trait约束和生命周期可以同时使用
   - 使用where子句可以使代码更清晰

生命周期是Rust所有权系统的重要组成部分，它使Rust能够在编译时检查引用的有效性，而不需要垃圾收集器。虽然一开始可能会觉得复杂，但它为Rust提供了内存安全的重要保障。
*/