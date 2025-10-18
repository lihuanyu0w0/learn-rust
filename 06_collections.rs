// 06_collections.rs - Rust常见集合

// 导入HashMap和HashSet
use std::collections::{HashMap, HashSet, BTreeMap, BTreeSet};

fn main() {
    println!("Rust常见集合示例");
    
    // 1. Vector (Vec<T>)
    println!("\n1. Vector集合:");
    
    // 创建vector
    let mut v1: Vec<i32> = Vec::new(); // 空vector
    let v2 = vec![1, 2, 3, 4, 5]; // 使用宏创建并初始化
    
    println!("v2: {:?}", v2);
    
    // 添加元素
    v1.push(6);
    v1.push(7);
    v1.push(8);
    println!("添加元素后的v1: {:?}", v1);
    
    // 访问元素
    println!("v2的第二个元素: {}", v2[1]); // 索引访问，越界会panic
    
    // 使用get方法安全访问
    match v2.get(10) {
        Some(value) => println!("v2的第11个元素: {}", value),
        None => println!("v2没有第11个元素"),
    }
    
    // 遍历vector
    println!("遍历v2:");
    for i in &v2 {
        println!("元素: {}", i);
    }
    
    // 遍历并修改
    println!("遍历并修改v1:");
    for i in &mut v1 {
        *i += 50; // 使用解引用操作符修改值
    }
    println!("修改后的v1: {:?}", v1);
    
    // 2. String
    println!("\n2. String类型:");
    
    // 创建String
    let mut s1 = String::new(); // 空字符串
    let s2 = String::from("hello"); // 从字符串字面量创建
    let s3 = "world".to_string(); // 使用to_string方法
    
    println!("s2: {}", s2);
    println!("s3: {}", s3);
    
    // 拼接字符串
    s1.push_str("hello"); // 追加字符串切片
    s1.push('!'); // 追加单个字符
    println!("s1: {}", s1);
    
    // 使用+操作符连接字符串
    let s4 = s2 + &s3; // 注意s2的所有权转移给s4，s3使用引用
    println!("s4: {}", s4);
    // println!("s2: {}", s2); // 取消注释会导致编译错误，因为s2已经被移动
    
    // 使用format!宏连接多个字符串
    let s5 = String::from("tic");
    let s6 = String::from("tac");
    let s7 = String::from("toe");
    let s8 = format!("{}-{}-{}", s5, s6, s7);
    println!("s8: {}", s8); // s5, s6, s7仍然有效
    
    // 字符串索引
    println!("字符串不支持直接索引访问字符");
    
    // 遍历字符串
    println!("遍历字符串的Unicode标量值:");
    for c in s8.chars() {
        print!("{} ", c);
    }
    println!();
    
    println!("遍历字符串的字节:");
    for b in s8.bytes() {
        print!("{} ", b);
    }
    println!();
    
    // 3. HashMap<K, V>
    println!("\n3. HashMap集合:");
    
    // 创建HashMap
    let mut scores = HashMap::new();
    
    // 插入键值对
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    println!("scores: {:?}", scores);
    
    // 访问值
    let team_name = String::from("Blue");
    match scores.get(&team_name) {
        Some(score) => println!("Blue队的分数: {}", score),
        None => println!("未找到该队的分数"),
    }
    
    // 遍历HashMap
    println!("遍历scores:");
    for (key, value) in &scores {
        println!("{}: {}", key, value);
    }
    
    // 更新HashMap
    println!("更新Yellow队的分数:");
    scores.insert(String::from("Yellow"), 100);
    println!("更新后的scores: {:?}", scores);
    
    // 只在键不存在时插入
    println!("只在键不存在时插入Green队:");
    scores.entry(String::from("Green")).or_insert(30);
    scores.entry(String::from("Yellow")).or_insert(500); // 不会更新，因为Yellow已存在
    println!("插入后的scores: {:?}", scores);
    
    // 基于旧值更新
    println!("基于旧值更新Red队的分数:");
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    
    println!("单词计数: {:?}", map);
    
    // 4. HashSet<T>
    println!("\n4. HashSet集合:");
    
    // 创建HashSet
    let mut set = HashSet::new();
    
    // 插入元素
    set.insert(1);
    set.insert(2);
    set.insert(3);
    set.insert(2); // 重复元素不会被插入
    
    println!("set: {:?}", set);
    println!("set包含2吗? {}", set.contains(&2));
    
    // 删除元素
    set.remove(&2);
    println!("删除2后的set: {:?}", set);
    
    // 遍历HashSet
    println!("遍历set:");
    for item in &set {
        println!("元素: {}", item);
    }
    
    // 集合操作
    let set1: HashSet<_> = [1, 2, 3, 4].iter().cloned().collect();
    let set2: HashSet<_> = [3, 4, 5, 6].iter().cloned().collect();
    
    println!("set1: {:?}", set1);
    println!("set2: {:?}", set2);
    println!("交集: {:?}", set1.intersection(&set2));
    println!("并集: {:?}", set1.union(&set2));
    println!("差集: {:?}", set1.difference(&set2));
    
    // 5. BTreeMap和BTreeSet
    println!("\n5. BTreeMap和BTreeSet:");
    
    // BTreeMap按键排序
    let mut btree_map = BTreeMap::new();
    btree_map.insert("c", 3);
    btree_map.insert("a", 1);
    btree_map.insert("b", 2);
    println!("BTreeMap(按键排序): {:?}", btree_map);
    
    // BTreeSet按值排序
    let mut btree_set = BTreeSet::new();
    btree_set.insert(3);
    btree_set.insert(1);
    btree_set.insert(2);
    println!("BTreeSet(按值排序): {:?}", btree_set);
}

/*
Rust集合总结:

1. Vector (Vec<T>)
   - 动态数组，存储相同类型的元素
   - 连续内存分配
   - 常用操作: push, pop, get, len, is_empty
   - 索引访问使用[]，越界会panic
   - 安全访问使用get方法，返回Option<T>

2. String
   - UTF-8编码的可变字符串
   - 基于Vec<u8>实现
   - 常用操作: push_str, push, len
   - 不支持直接索引访问单个字符
   - 可以遍历chars()或bytes()
   - 连接字符串: +操作符或format!宏

3. HashMap<K, V>
   - 哈希表，存储键值对
   - 需要导入std::collections::HashMap
   - 常用操作: insert, get, contains_key, remove
   - 使用entry API进行复杂的插入/更新操作
   - 默认使用std::collections::hash_map::RandomState作为哈希函数

4. HashSet<T>
   - 无序集合，存储唯一元素
   - 需要导入std::collections::HashSet
   - 常用操作: insert, contains, remove
   - 支持集合操作: intersection, union, difference

5. 有序集合: BTreeMap和BTreeSet
   - 基于B树实现，保持键/值有序
   - 需要导入std::collections::{BTreeMap, BTreeSet}
   - 性能特点: 查找、插入、删除的时间复杂度为O(log n)

集合选择指南:
- 需要连续存储的可变数组: Vec
- 需要字符串操作: String
- 需要键值对查找: HashMap
- 需要存储唯一元素: HashSet
- 需要有序集合: BTreeMap或BTreeSet
*/