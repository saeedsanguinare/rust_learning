fn main(){
    let s1 = String::from("hello"); // owned string
    let len = calculate_length(&s1); // pass reference to s1
    println!("the length of '{}' is {}", s1, len);

    let mut s = String::from("hello");

    add_exclamation(&mut s); // pass mutable reference to s
    println!("the string is now '{}'", s);
}

fn calculate_length(s: &String) -> usize { // s is a reference to a string
    s.len() // return length of string
}

fn add_exclamation(s: &mut String) { // s is a mutable reference to a string
    s.push_str("!"); // add exclamation mark to string
}
