fn main(){
   // scalars
   let age  = 18; // non negative 32 bit integer
   let num = -100; // default for numbers if you don't specify type
   let temp = 36.6; // 64 bit floating point number
   let is_active = true;
   let grade = 'A'; // a single character
    println!("age: {}, temp: {}, active: {}, grade: {}, num: {}", age, temp,
     is_active, grade, num);

   // compound types

   // tuples
   let person : (&str, u32, u32) = ("Maya", 29, 50000); // a tuple can hold multiple types
   println!("name: {}, age: {}, salary: {}", person.0, person.1, person.2); // access tuple values by index

   // arrays

   let scores : [i32; 3]  = [90, 85, 100];
   println!("scores: {}, {}, {}", scores[0], scores[1], scores[2]); // access array values by index

   
}
