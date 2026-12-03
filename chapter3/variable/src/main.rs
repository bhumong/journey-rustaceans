fn main() {
    // let mut x = 5;
    // println!("the value of x is: {x}");
    // x = 6;
    // println!("the value of x is: {x}");
    //
    // Shadow
    let x = 5;

    let x = x + 1;
    {
        let x = x * 2;
        println!("the value of x in inner scope is: {x}");
    }
    println!("the value of x is: {x}");

    let mut x: u32 = 1;
    {
        let mut x = x * 2;
        println!("the value of x in inner scope is: {x}");
    }
    println!("the value of x is: {x}");
}
