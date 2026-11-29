fn main() {
    let mut fib: [u128; 2] = [0, 1];

    println!("Input a positive integer to get the fibonnaci sequence value of: ");
    let mut input = String::new();
    std::io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    let n: usize = input.trim().parse().expect("Please enter a valid number");

    if n == 0 {
        println!("The result is: 0");
        return;
    } else if n == 1 {
        println!("The result is: 1");
        return;
    }

    for _ in 2..n {
        let fib0 = fib[0];
        let fib1 = fib[1];
        fib[0] = fib1;
        fib[1] = fib0 + fib1;
    }

    let result = fib[0] + fib[1];
    println!("The result is: {}", result);
}
