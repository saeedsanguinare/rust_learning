use std::collections::HashMap;

fn main(){
    let mut ages: HashMap<String, u32> = HashMap::new();
    ages.insert(String::from("Alice"), 30);
    ages.insert(String::from("Bob"), 25);

    if let Some(age) = ages.get("Alice"){
        println!("Alice is {}", age);
    }

    for(name, age) in &ages{
        println!("{} is {}", name, age);
    }
}