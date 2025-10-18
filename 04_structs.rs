// 04_structs.rs - Rust结构体

fn main() {
    println!("Rust结构体示例");
    
    // 1. 结构体定义和实例化
    println!("\n1. 结构体定义和实例化:");
    let mut user1 = User {
        email: String::from("someone@example.com"),
        username: String::from("someusername123"),
        active: true,
        sign_in_count: 1,
    };
    
    println!("用户信息: 邮箱={}, 用户名={}, 活跃={}, 登录次数={}", 
             user1.email, user1.username, user1.active, user1.sign_in_count);
    
    // 修改结构体实例的字段
    user1.email = String::from("anotheremail@example.com");
    println!("更新后的邮箱: {}", user1.email);
    
    // 2. 使用字段初始化简写语法
    println!("\n2. 字段初始化简写语法:");
    let email = String::from("user@example.com");
    let username = String::from("newuser");
    
    let user2 = User {
        email,  // 等同于 email: email
        username, // 等同于 username: username
        active: true,
        sign_in_count: 1,
    };
    
    println!("用户2信息: 邮箱={}, 用户名={}", user2.email, user2.username);
    
    // 3. 结构体更新语法
    println!("\n3. 结构体更新语法:");
    let user3 = User {
        email: String::from("third@example.com"),
        username: String::from("thirduser"),
        ..user2  // 复制user2的其他字段
    };
    
    println!("用户3信息: 活跃={}, 登录次数={}", user3.active, user3.sign_in_count);
    
    // 4. 元组结构体
    println!("\n4. 元组结构体:");
    let black = Color(0, 0, 0);
    let origin = Point(0.0, 0.0, 0.0);
    
    println!("黑色RGB值: {}, {}, {}", black.0, black.1, black.2);
    println!("原点坐标: {}, {}, {}", origin.0, origin.1, origin.2);
    
    // 5. 单元结构体
    println!("\n5. 单元结构体:");
    let subject = AlwaysEqual;
    notify(subject);
    
    // 6. 结构体方法
    println!("\n6. 结构体方法:");
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };
    
    println!("矩形面积: {}", rect1.area());
    println!("矩形宽度: {}", rect1.width()); // getter方法
    
    // 7. 带多个参数的方法
    println!("\n7. 带多个参数的方法:");
    let rect2 = Rectangle {
        width: 10,
        height: 40,
    };
    let rect3 = Rectangle {
        width: 60,
        height: 45,
    };
    
    println!("rect1 可以容纳 rect2: {}", rect1.can_hold(&rect2));
    println!("rect1 可以容纳 rect3: {}", rect1.can_hold(&rect3));
    
    // 8. 关联函数
    println!("\n8. 关联函数:");
    let square = Rectangle::square(30);
    println!("正方形面积: {}", square.area());
    println!("正方形尺寸: {} x {}", square.width, square.height);
    
    // 9. 多个impl块
    println!("\n9. 多个impl块:");
    println!("矩形周长: {}", rect1.perimeter());
}

// 定义一个结构体
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

// 元组结构体
struct Color(i32, i32, i32);
struct Point(f64, f64, f64);

// 单元结构体（没有任何字段）
struct AlwaysEqual;

fn notify(subject: AlwaysEqual) {
    println!("发送通知");
}

// 矩形结构体
struct Rectangle {
    width: u32,
    height: u32,
}

// 为Rectangle实现方法
impl Rectangle {
    // 方法，第一个参数是&self
    fn area(&self) -> u32 {
        self.width * self.height
    }
    
    // getter方法
    fn width(&self) -> u32 {
        self.width
    }
    
    // 带参数的方法
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
    
    // 关联函数（没有self参数），通常用作构造函数
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

// 可以有多个impl块
impl Rectangle {
    fn perimeter(&self) -> u32 {
        2 * (self.width + self.height)
    }
}

/*
Rust结构体总结:

1. 结构体类型:
   - 具名字段结构体: 最常用的结构体类型
   - 元组结构体: 字段没有名称，只有类型
   - 单元结构体: 没有任何字段

2. 结构体实例化:
   - 字段初始化简写: 当变量名与字段名相同时可以简写
   - 更新语法: 使用..other_struct复制其他字段的值

3. 方法:
   - 在impl块中定义
   - 第一个参数通常是&self(不可变引用)
   - 可以使用&mut self(可变引用)或self(获取所有权)

4. 关联函数:
   - 在impl块中定义，但没有self参数
   - 使用::语法调用
   - 常用作构造函数

5. 多个impl块:
   - 可以为同一个结构体定义多个impl块
   - 有助于代码组织和条件编译
*/