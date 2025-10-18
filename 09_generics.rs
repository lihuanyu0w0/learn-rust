// 09_generics.rs - Rust泛型

// 定义一个泛型结构体
struct Point<T> {
    x: T,
    y: T,
}

// 为泛型结构体实现方法
impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
    
    fn y(&self) -> &T {
        &self.y
    }
    
    // 泛型方法，参数和返回值都使用泛型
    fn mixup<U>(self, other: Point<U>) -> Point<(T, U)> {
        Point {
            x: (self.x, other.x),
            y: (self.y, other.y),
        }
    }
}

// 为特定类型实现方法
impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// 定义多参数泛型结构体
struct Rectangle<T, U> {
    width: T,
    height: U,
}

// 为多参数泛型结构体实现方法
impl<T, U> Rectangle<T, U> {
    fn new(width: T, height: U) -> Self {
        Rectangle { width, height }
    }
}

// 定义泛型枚举
enum Option<T> {
    None,
    Some(T),
}

// 定义多参数泛型枚举
enum Result<T, E> {
    Ok(T),
    Err(E),
}

// 定义带有泛型约束的函数
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    
    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    
    largest
}

// 使用where子句简化泛型约束
fn some_function<T, U>(t: T, u: U) -> i32
where
    T: Display + Clone,
    U: Clone + Debug,
{
    // 函数实现...
    42
}

// 导入必要的trait
use std::fmt::{Display, Debug};

// 定义一个泛型函数，接受任何实现了Display trait的类型
fn print_item<T: Display>(item: T) {
    println!("{}", item);
}

// 引用版本的largest函数
fn get_largest_ref<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    
    for item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    
    largest
}

// 泛型结构体作为函数参数
fn process_point<T: Display + Debug>(point: &Point<T>) {
    println!("Point: x={}, y={:?}", point.x(), point.y());
}

// 定义一个trait用于演示泛型约束
pub trait Summary {
    fn summarize(&self) -> String;
    
    // 默认实现
    fn summarize_author(&self) -> String {
        String::from("Unknown")
    }
}

// 为具体类型实现trait
impl Summary for String {
    fn summarize(&self) -> String {
        format!("字符串长度: {}", self.len())
    }
}

// 定义泛型结构体并为其实现trait
struct NewsArticle<T> {
    headline: T,
    location: T,
    author: T,
    content: T,
}

impl<T: Display> Summary for NewsArticle<T> {
    fn summarize(&self) -> String {
        format!("{} - {} - {}", self.headline, self.author, self.location)
    }
}

fn main() {
    println!("Rust泛型示例");
    
    // 1. 泛型函数
    println!("\n1. 泛型函数:");
    let number_list = vec![34, 50, 25, 100, 65];
    let result = largest(&number_list);
    println!("最大数字: {}", result);
    
    let char_list = vec!['y', 'm', 'a', 'q'];
    let result = largest(&char_list);
    println!("最大字符: {}", result);
    
    // 2. 泛型结构体
    println!("\n2. 泛型结构体:");
    let integer_point = Point { x: 5, y: 10 };
    let float_point = Point { x: 5.0, y: 10.0 };
    
    println!("整数点 x: {}, y: {}", integer_point.x(), integer_point.y());
    println!("浮点点点 x: {}, y: {}", float_point.x(), float_point.y());
    
    // 3. 泛型方法
    println!("\n3. 泛型方法:");
    let p1 = Point { x: 5, y: 10.4 };
    let p2 = Point { x: "Hello", y: "World" };
    
    let p3 = p1.mixup(p2);
    println!("混合点 p3.x: {:?}, p3.y: {:?}", p3.x, p3.y);
    
    // 4. 为特定类型实现方法
    println!("\n4. 为特定类型实现方法:");
    let float_point = Point { x: 3.0, y: 4.0 };
    println!("距离原点: {}", float_point.distance_from_origin());
    
    // 5. 多参数泛型结构体
    println!("\n5. 多参数泛型结构体:");
    let rect = Rectangle::new(10, 20.5);
    println!("矩形宽度: {}, 高度: {}", rect.width, rect.height);
    
    // 6. 泛型约束
    println!("\n6. 泛型约束:");
    let string1 = String::from("long string is long");
    print_item(string1);
    
    // 7. 引用版本的泛型函数
    println!("\n7. 引用版本的泛型函数:");
    let numbers = vec![10, 20, 30, 40, 50];
    let largest_num = get_largest_ref(&numbers);
    println!("最大数字(引用版本): {}", largest_num);
    
    // 8. 泛型结构体作为函数参数
    println!("\n8. 泛型结构体作为函数参数:");
    let point = Point { x: 10, y: 20 };
    process_point(&point);
    
    // 9. 泛型trait
    println!("\n9. 泛型trait:");
    let message = String::from("Hello, world!");
    println!("消息摘要: {}", message.summarize());
    
    // 10. 泛型性能
    println!("\n10. 泛型性能:");
    println!("Rust的泛型在编译时进行单态化，运行时没有性能开销");
    println!("单态化: 编译器为每种具体类型生成专门的代码");
}