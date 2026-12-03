fn main() {
    let guess: u32 = "42".parse().expect("not a number");
    println!("guess: {guess}");

    // let x: fsize = 2.0;
    // println!("{x}")
    //

    // let mut tup = (500, 6.4, 1);
    // let (x, y, z) = tup;

    // println!("y: {y}");
    // println!("x: {}", tup.0);

    // tup.0 = 300;

    // println!("x: {}", tup.0);

    // let months = ["jan", "feb", "mar", "apr", "may", "jun", "jul"];

    // println!("months: {}", months[0]);

    // let a: [i32; 5] = [1, 2, 3, 4, 5];

    // println!("a size: {}", a.len());

    // let a = [0; 3];
    // println!("a size: {}", a.len());
    //

    let a: [i32; 5] = [1, 2, 3, 4, 5];

    println!("please enter an array index.");

    let mut index = String::new();

    std::io::stdin()
        .read_line(&mut index)
        .expect("failed to read line");

    let index: usize = index.trim().parse().expect("index enter was not a number");

    let element = a[index];

    println!("value of a[{index}] = {element}");
}
