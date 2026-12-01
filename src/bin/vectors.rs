fn main(){
    let mut scores: Vec<i32> = Vec::new();
    scores.push(90);
    scores.push(85);

    for score in &scores{
        println!("Score: {}", score);
    }

    println!("first score: {}", scores[0]);

    let owned: String = String::from("hello");
    let borrowed: &str = "world";

    println!("{}, {}", owned, borrowed);
}