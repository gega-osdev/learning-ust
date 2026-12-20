//use std::fmt;

fn main() {
    let mut numbers = [12, 13, 14, 15];
    println!("array: {}, nother array: {}", numbers[0], numbers[1]);

    numbers[3] = 23;
    println!("modifed array: {}", numbers[3]);

    println!("all element of array printed: {:?}", numbers);

    let mut u8_array: [u8; 5] = [0, 1, 2, 3, 4];
    println!("first element of u8_array: {}, and the last element: {}",u8_array[0], u8_array[4]);
    u8_array[2] = 23;
    println!("the changed array; {}", u8_array[2]);
    println!("all of the u8_array printed: {:?}", u8_array);
}
