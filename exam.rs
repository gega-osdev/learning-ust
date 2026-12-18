//#[allow(dead_code)]
struct Human {
    name: String,
    age: u8,
    height: u8,
    users_email: String,
    goes_to_college: bool,
}

fn main() {
    let p1 = Human {
        name: String::from("bob"),
        age: 17,
        height: 250, //:)
        users_email: String::from("examplemail@gmail.com"),
        goes_to_college: true,
    };

    println!("name: {}", p1.name);
    println!("age: {}", p1.age);
    println!("height: {}", p1.height);
    println!("users_email: {}", p1.users_email);
    println!("goes to college?: {}", p1.goes_to_college);
}
