
fn rectangle(x: i32, y: i32) {
    let mut county= 1;
    let mut countx= 1;
    let mut star: String = String::from("*");
    while countx <= x {
        countx += 1;
        star.push_str("*");
    }
        
    while county <= y {
        county += 1;
        println!("{}", star)
    }
}
fn main() {
    rectangle(7, 5);

    println!("--------------------------------------------");

    rectangle(3, 9);
}