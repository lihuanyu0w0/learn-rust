// 10_traits.rs - Rust Trait特性

// 导入必要的模块
use std::fmt;

// 1. 定义一个基本的Trait
pub trait Summary {
    // 必须实现的方法
    fn summarize(&self) -> String;
    
    // 带默认实现的方法
    fn summarize_author(&self) -> String {
        String::from("未知作者")
    }
    
    // 可以在默认实现中调用其他方法
    fn summarize_with_author(&self) -> String {
        format!("{} (by {})", self.summarize(), self.summarize_author())
    }
}

// 2. 为类型实现Trait
pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
    
    // 覆盖默认实现
    fn summarize_author(&self) -> String {
        format!("作者: {}", self.author)
    }
}

pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

// 3. Trait作为参数
// 3.1 隐式实现
fn notify(item: &impl Summary) {
    println!("头条新闻! {}", item.summarize());
}

// 3.2 Trait约束语法
fn notify_generic<T: Summary>(item: &T) {
    println!("头条新闻(泛型)! {}", item.summarize());
}

// 3.3 多个Trait约束
fn notify_multiple<T: Summary + fmt::Display>(item: &T) {
    println!("带显示的通知: {}", item);
    println!("摘要: {}", item.summarize());
}

// 3.4 使用where子句简化
fn some_function<T, U>(t: &T, u: &U) -> i32
where
    T: Summary + Clone,
    U: Clone + fmt::Debug,
{
    42
}

// 4. Trait作为返回类型
fn returns_summarizable() -> impl Summary {
    Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    }
}

// 5. 派生Trait
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

// 6. 运算符Trait
impl std::ops::Add for Point {
    type Output = Point;
    
    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

// 7. Drop Trait - 资源清理
struct CustomSmartPointer {
    data: String,
}

impl Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("删除CustomSmartPointer，数据为: {}", self.data);
    }
}

// 8. 关联类型（Associated Types）
pub trait Iterator {
    type Item; // 关联类型
    
    fn next(&mut self) -> Option<Self::Item>;
}

// 9. 继承其他Trait
pub trait OutlinePrint: fmt::Display {
    fn outline_print(&self) {
        let output = self.to_string();
        let len = output.len();
        println!("{}", "*".repeat(len + 4));
        println!("* {}", output);
        println!("{}", "*".repeat(len + 4));
    }
}

// 为类型实现继承的Trait
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl OutlinePrint for Point {}

// 10. 完全限定语法
struct Human {
    name: String,
}

pub trait Pilot {
    fn fly(&self);
}

pub trait Wizard {
    fn fly(&self);
}

impl Pilot for Human {
    fn fly(&self) {
        println!("{}作为飞行员在驾驶飞机", self.name);
    }
}

impl Wizard for Human {
    fn fly(&self) {
        println!("{}作为巫师在飞行", self.name);
    }
}

impl Human {
    fn fly(&self) {
        println!("{}正在用自己的方法飞行", self.name);
    }
}

// 11. 父Trait作为Super Trait
pub trait WriteAndDisplay: fmt::Display {
    fn write_with_prefix(&self, prefix: &str) -> String {
        format!("{}: {}", prefix, self)
    }
}

impl WriteAndDisplay for Point {}

fn main() {
    println!("Rust Trait特性示例");
    
    // 1. 创建实现了Summary Trait的实例
    println!("\n1. 创建实现了Summary Trait的实例:");
    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    };
    
    let article = NewsArticle {
        headline: String::from("熊猫宝宝出生了"),
        location: String::from("中国成都"),
        author: String::from("动物爱好者"),
        content: String::from("一个可爱的熊猫宝宝在成都出生了!"),
    };
    
    // 2. 调用Trait方法
    println!("\n2. 调用Trait方法:");
    println!("推文摘要: {}", tweet.summarize());
    println!("文章摘要: {}", article.summarize());
    println!("推文作者: {}", tweet.summarize_author()); // 使用默认实现
    println!("文章作者: {}", article.summarize_author()); // 使用覆盖的实现
    
    // 3. 调用带有默认实现的组合方法
    println!("\n3. 调用带有默认实现的组合方法:");
    println!("带作者的推文摘要: {}", tweet.summarize_with_author());
    println!("带作者的文章摘要: {}", article.summarize_with_author());
    
    // 4. 使用Trait作为函数参数
    println!("\n4. 使用Trait作为函数参数:");
    notify(&tweet);
    notify(&article);
    notify_generic(&tweet);
    
    // 5. 返回实现了Trait的类型
    println!("\n5. 返回实现了Trait的类型:");
    let summarizable = returns_summarizable();
    println!("返回的摘要: {}", summarizable.summarize());
    
    // 6. 使用派生Trait
    println!("\n6. 使用派生Trait:");
    let p1 = Point { x: 1, y: 2 };
    let p2 = Point { x: 1, y: 2 };
    let p3 = Point { x: 3, y: 4 };
    println!("p1: {:?}", p1);
    println!("p1 == p2: {}", p1 == p2);
    println!("p1 == p3: {}", p1 == p3);
    
    // 7. 使用运算符Trait
    println!("\n7. 使用运算符Trait:");
    let p4 = p1 + p3;
    println!("p1 + p3 = {:?}", p4);
    
    // 8. 使用Drop Trait
    println!("\n8. 使用Drop Trait:");
    {
        let c = CustomSmartPointer { data: String::from("我的数据") };
        println!("CustomSmartPointer创建了");
    } // c在这里被丢弃，调用drop方法
    
    // 9. 使用OutlinePrint Trait
    println!("\n9. 使用OutlinePrint Trait:");
    let p = Point { x: 10, y: 20 };
    p.outline_print();
    
    // 10. 使用完全限定语法
    println!("\n10. 使用完全限定语法:");
    let person = Human { name: String::from("张三") };
    person.fly(); // 调用实例方法
    Pilot::fly(&person); // 调用Pilot Trait的方法
    Wizard::fly(&person); // 调用Wizard Trait的方法
    
    // 11. 使用WriteAndDisplay Trait
    println!("\n11. 使用WriteAndDisplay Trait:");
    println!("{}", p.write_with_prefix("坐标点"));
    
    // 12. 总结
    println!("\n12. Trait总结:");
    println!("- Trait类似于接口，定义了类型可以实现的行为");
    println!("- 可以有默认实现和必须实现的方法");
    println!("- 可以作为参数、返回类型和泛型约束");
    println!("- 支持继承其他Trait");
    println!("- 可以定义关联类型");
    println!("- 可以重载运算符");
}

/*
Rust Trait特性总结:

1. Trait定义:
   - 使用trait关键字定义
   - 可以包含方法签名和默认实现
   - 方法可以在默认实现中调用其他方法

2. Trait实现:
   - 使用impl Trait for Type语法
   - 必须实现所有没有默认实现的方法
   - 可以覆盖默认实现
   - 一个类型可以实现多个Trait
   - Trait可以在任何地方实现，只要类型或Trait至少有一个是本地的

3. Trait作为参数:
   - 隐式实现: fn function(item: &impl Trait) {}
   - 泛型约束: fn function<T: Trait>(item: &T) {}
   - 多个约束: fn function<T: Trait1 + Trait2>(item: &T) {}
   - where子句: fn function<T, U>(t: &T, u: &U) where T: Trait1, U: Trait2 {}

4. Trait作为返回类型:
   - 使用impl Trait语法
   - 只能返回单一具体类型

5. 特殊Trait:
   - 派生Trait: Debug, Clone, Copy, PartialEq, Eq等
   - 运算符Trait: Add, Sub, Mul, Div等
   - Drop Trait: 资源清理
   - Iterator Trait: 迭代器实现

6. 高级特性:
   - 关联类型: 在Trait中定义类型占位符
   - 继承Trait: 一个Trait可以依赖其他Trait
   - 完全限定语法: 解决方法名冲突
   - 父Trait(Super Trait): 作为约束的Trait

Trait是Rust中实现多态的主要方式，提供了一种声明和使用共享行为的机制，而无需使用继承。
*/