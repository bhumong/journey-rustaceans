fn main() {
    println!("Hello, world!");
    another(2);
    print_label(3, 'c');

    let y = {
        let x = 3;
        x + 1
    };
    println!("val of y: {y}");

    let fi = five();
    println!("the value of fi: {fi}")
}
fn five() -> i32 {
    return 5;
}

fn another(x: i32) {
    println!("x is {x}");
}

fn print_label(value: i32, label: char) {
    println!("the measurement is: {value}{label}")
}
