fn main() {
    // 1. Mutable variable
    let mut score = 10;
    score += 5;
    println!("Score: {score}");

    // 2. Borrowing instead of moving ownership
    let player = String::from("Shawn");
    greet(&player);
    println!("Welcome back, {player}!");

    // 3. Handling Option<i32> safely with match
    let bonus = get_bonus(score);
    match bonus {
        Some(val) => println!("Bonus: {val}"),
        None => println!("No bonus"),
    }
}

fn greet(name: &str) {
    println!("Hello, {name}!");
}

fn get_bonus(score: i32) -> Option<i32> {
    if score >= 15 {
        Some(100)
    } else {
        None
    }
}
