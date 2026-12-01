fn main(){

    greet("Saeed");
    println!("{}", add(10, 20));

}

fn greet(name: &str){
    println!("Hello {}", name);
}

fn add(a: i32, b: i32) -> i32 {
    a+b // is an expression, so it doesn't need a semicolon
}
