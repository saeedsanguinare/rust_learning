fn main(){
    let num = 6;
    if num%2 == 0 {
        println!("the number is even");
    }
    else{
        println!("the number is odd");
    }

    let label = if num%2 == 0 {"even"} else {"odd"};
    println!("the number is {}", label);

    // loops

    let mut cnt = 0;
    let result = loop {
        cnt +=1;
        if cnt == 5{
            break cnt * 2
        }
    };
    println!("the result is {}", result);

    let mut n = 3;
    while n!=0 {
        println!("{}!", n);
        n -= 1;
    }

    println!("LIFTOFF!!!");

    for i in 1..4 {
        println!("{}!", i);
    }

    let scores = [90, 85, 100];
    for score in scores {
        println!("score: {}", score);
    }
}