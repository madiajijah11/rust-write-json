use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct Person {
    name: String,
    age: u8,
    phones: Vec<String>,
}

fn main() {
    let person = Person {
        name: "John Doe".to_string(),
        age: 30,
        phones: vec!["+44 1234567".to_string(), "+44 2345678".to_string()],
    };

    let json_string = serde_json::to_string(&person).unwrap();
    println!("{}", json_string);
}
