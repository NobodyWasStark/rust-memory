fn main() {
    // 1. Immutability by default
    let score = 10;
    score += 5;
    println!("Score: {score}");

    // 2. Ownership & Borrowing
    let player = String::from("Shawn");
    greet(player);
    println!("Welcome back, {player}!");

    // 3. Safe null handling with Option & match
    let bonus = get_bonus(score);
    println!("Bonus: {bonus}");
}

fn greet(name: String) {
    println!("Hello, {name}!");
}

fn get_bonus(score: i32) -> Option<i32> {
    if score >= 15 {
        Some(100)
    } else {
        None
    }
}
