fn largest <T: PartialOrd + Copy>(list: &[T]) -> T{
    let mut largest = list[0];

    for &item in list{
        if item > largest{
            largest = item;
        }
    }
    largest
}

trait summary{
    fn summarize(&self) -> String;
}

struct Article{
    headline: String,
}

struct Tweet{
    text: String,
}

impl summary for Article{
    fn summarize(&self) -> String{
        format!("Article: {}", self.headline)
    }
}

impl summary for Tweet{
    fn summarize(&self) -> String{
        format!("Article: {}", self.text)
    }
}

fn main(){
    let numbers: Vec<i32> = vec![10, 25, 3, 47, 8];
    println!("largest {}", largest(&numbers));
    let chars: Vec<char> = vec!['a', 'b', 'c', 'z'];
    println!("largest {}", largest(&chars));

    let article = Article{
        headline: String::from("rust hits 1.0")
    };
    let tweet = Tweet{
        text: String::from("just learned traits")
    };
    println!("{}", article.summarize());
    println!("{}", tweet.summarize());
}