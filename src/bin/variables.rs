const MAX_POINTS: u32 = 100_000; // constant variables are immutable and must have a type
fn main() {
    let x = 5; // immutable variables means it cannot be changed after set
    println!("x is {}", x); // {} this is a placeholder

    // shadowing
    let y = 5;
    println!("y is {}", y);

    let y = y+1;
    let y = y+2;
    println!("y is {}", y);
}