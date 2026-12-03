fn main() {
    // let number = 8;
    // if number < 5 {
    //     println!("true");
    // } else {
    //     println!("false")
    // }

    // let is_even = if number % 2 == 0 { true } else { false };

    // println!("is_even: {is_even}");
    //
    // let mut i = 0;
    // loop {
    //     if i == 5 {
    //         break;
    //     }
    //     println!("i: {i}");
    //     i = i + 1;
    // }

    // let mut counter = 0;

    // let result = loop {
    //     counter += 1;
    //     if counter == 10 {
    //         break counter * 2;
    //     }
    // };
    // println!("result: {result}");

    // let mut count = 0;
    // 'countin_up: loop {
    //     println!("count={count}");
    //     let mut remaining = 10;

    //     loop {
    //         println!("remaining={remaining}");
    //         if remaining == 9 {
    //             break;
    //         }
    //         if count == 2 {
    //             break 'countin_up;
    //         }
    //         remaining -= 1;
    //     }

    //     count += 1;
    // }
    // println!("End count = {count}");

    // let a = [10, 20, 30];

    // for element in a {
    //     println!("element: {element}");
    // }

    // for number in (1..4).rev() {
    //     println!("{number}");
    // }
    let a = [5; 10];
    let mut sum = 0;
    for x in a {
        sum += x;
    }
    println!("{sum}")
}
