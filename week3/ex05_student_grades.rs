// Week 3 - Experiment 5: Student grades based on overall score
//   score > 90 -> 'A'    score > 75 -> 'B'    score > 65 -> 'C'    else -> 'D'
// Run with Cargo:  cargo run --bin ex05_student_grades
// Run with rustc:  rustc week3/ex05_student_grades.rs -o /tmp/ex05 && /tmp/ex05

fn calculate_grade(score: u32) -> char {
    if score > 90 {
        'A'
    } else if score > 75 {
        'B'
    } else if score > 65 {
        'C'
    } else {
        'D' // score is 65 or below (the specification lists only A/B/C)
    }
}

fn main() {
    let scores = vec![95, 85, 78, 60, 70];

    for (i, &score) in scores.iter().enumerate() {
        let grade = calculate_grade(score);
        println!("Student {}: Score = {}, Grade = {}", i + 1, score, grade);
    }
}
