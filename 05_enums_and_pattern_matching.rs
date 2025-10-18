// 05_enums_and_pattern_matching.rs - Rust枚举和模式匹配

// 导入标准库的io模块用于输入
use std::io;

fn main() {
    println!("Rust枚举和模式匹配示例");
    
    // 1. 枚举定义
    println!("\n1. 枚举定义:");
    let coin = Coin::Quarter(UsState::Alaska);
    println!("硬币的价值: {} 美分", value_in_cents(coin));
    
    // 2. Option枚举
    println!("\n2. Option枚举:");
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    
    println!("five: {:?}", five);
    println!("six: {:?}", six);
    println!("none: {:?}", none);
    
    // 3. match表达式
    println!("\n3. match表达式:");
    let dice_roll = 9;
    match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        other => move_player(other), // 通配符模式
    }
    
    // 4. match与Option结合
    println!("\n4. match与Option结合:");
    let some_number = Some(3);
    let no_number: Option<i32> = None;
    
    println!("some_number的值 + 1 = {:?}", plus_one_match(some_number));
    println!("no_number的值 + 1 = {:?}", plus_one_match(no_number));
    
    // 5. if let语法糖
    println!("\n5. if let语法糖:");
    let config_max = Some(3u8);
    if let Some(max) = config_max {
        println!("配置最大值为: {}", max);
    }
    
    // 带else的if let
    let mut count = 0;
    let coin = Coin::Penny;
    if let Coin::Quarter(state) = coin {
        println!("来自 {:?} 的25美分硬币", state);
    } else {
        count += 1;
        println!("不是25美分硬币，计数: {}", count);
    }
    
    // 6. 解构枚举值
    println!("\n6. 解构枚举值:");
    let ip = IpAddr::V6(String::from("::1"));
    route(ip);
    
    // 7. 枚举的内部方法
    println!("\n7. 枚举的内部方法:");
    let message = Message::Write(String::from("Hello"));
    message.call();
    
    // 8. 模式匹配的其他用法
    println!("\n8. 模式匹配的其他用法:");
    let x = 5;
    match x {
        1 | 2 => println!("1 或 2"),
        3..=7 => println!("3到7之间(包含)") ,
        _ => println!("其他值"),
    }
    
    // 9. 解构结构体
    println!("\n9. 解构结构体:");
    let p = Point { x: 0, y: 7 };
    let Point { x: a, y: b } = p;
    println!("Point坐标: a={}, b={}", a, b);
    
    // 简写形式
    let Point { x, y } = p;
    println!("简写形式: x={}, y={}", x, y);
    
    // 10. 解构枚举变体中的结构体
    println!("\n10. 解构复杂数据:");
    let product = Product::Book {
        title: String::from("Rust编程"),
        author: String::from("Steve Klabnik"),
        price: 89.0,
    };
    describe_product(product);
}

// 定义一个硬币枚举
enum Coin {
    Penny,    // 1美分
    Nickel,   // 5美分
    Dime,     // 10美分
    Quarter(UsState), // 25美分，包含一个州信息
}

// 定义一个州枚举
enum UsState {
    Alabama,
    Alaska,
    // 其他州省略...
}

// 计算硬币的价值
fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("Lucky penny!"); // 可以在模式匹配的分支中执行多条语句
            1
        },
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("来自 {:?} 的25美分硬币", state);
            25
        },
    }
}

// Option是Rust标准库中的枚举，用于表示可能存在或不存在的值
// 标准库定义大致如下:
// enum Option<T> {
//     None,
//     Some(T),
// }

// 使用Option的函数
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

// 另一个使用match和Option的函数
fn plus_one_match(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

// 模拟游戏函数
fn add_fancy_hat() {
    println!("添加了一个华丽的帽子!");
}

fn remove_fancy_hat() {
    println!("移除了华丽的帽子!");
}

fn move_player(num_spaces: u8) {
    println!("移动了 {} 个空格", num_spaces);
}

// 定义IP地址枚举
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

// 路由函数
fn route(ip: IpAddr) {
    match ip {
        IpAddr::V4(a, b, c, d) => {
            println!("IPv4地址: {}.{}.{}.{}", a, b, c, d);
        },
        IpAddr::V6(s) => {
            println!("IPv6地址: {}", s);
        },
    }
}

// 定义消息枚举
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

// 为Message枚举实现方法
impl Message {
    fn call(&self) {
        match self {
            Message::Quit => println!("退出消息"),
            Message::Move { x, y } => println!("移动到坐标: ({}, {})", x, y),
            Message::Write(s) => println!("写入消息: {}", s),
            Message::ChangeColor(r, g, b) => println!("改变颜色为: RGB({}, {}, {})", r, g, b),
        }
    }
}

// 定义结构体
struct Point {
    x: i32,
    y: i32,
}

// 定义产品枚举
enum Product {
    Book {
        title: String,
        author: String,
        price: f64,
    },
    Electronics {
        name: String,
        brand: String,
        price: f64,
        warranty: u32, // 保修月数
    },
    Clothing {
        name: String,
        size: String,
        price: f64,
        color: String,
    },
}

// 描述产品
fn describe_product(product: Product) {
    match product {
        Product::Book { title, author, price } => {
            println!("书籍: {}", title);
            println!("作者: {}", author);
            println!("价格: ¥{}", price);
        },
        Product::Electronics { name, brand, price, warranty } => {
            println!("电子产品: {}", name);
            println!("品牌: {}", brand);
            println!("价格: ¥{}", price);
            println!("保修: {}个月", warranty);
        },
        Product::Clothing { name, size, price, color } => {
            println!("服装: {}", name);
            println!("尺寸: {}", size);
            println!("颜色: {}", color);
            println!("价格: ¥{}", price);
        },
    }
}

/*
Rust枚举和模式匹配总结:

1. 枚举定义:
   - 使用enum关键字定义
   - 可以有多个变体(variants)
   - 每个变体可以有不同的数据类型和结构

2. Option枚举:
   - 标准库中定义的枚举，表示可能存在或不存在的值
   - None表示不存在，Some(T)表示存在一个T类型的值
   - 避免了空指针问题

3. 模式匹配:
   - 使用match关键字进行模式匹配
   - 必须穷举所有可能的情况(或使用_通配符)
   - 可以解构枚举、元组和结构体
   - 支持范围匹配(1..=5)和或匹配(1 | 2)

4. 高级特性:
   - if let语法糖: 简化单一模式的匹配
   - 为枚举实现方法
   - 嵌套枚举和复杂数据结构

模式匹配是Rust中非常强大的功能，提供了类型安全的分支控制。
*/