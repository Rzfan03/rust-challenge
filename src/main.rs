fn main() {
    let mut umur = 18; // when variable is mutable, rust allow you to modify and change your variable.
    umur = 12; // but when not mut, variable can't change = constant.

    println!("{}", umur);
}

#[test]
fn variable_type() {
    // manifest typing
    let Umur: i32 = 18;
    let Tinggi: f64 = 176.9;

    // type inference
    let Age = 19;
    let Lebar = 165.1;

    println!("{} {} {} {}", Umur, Tinggi, Age, Lebar)
}

#[test]

fn variable_predefine() {
    let a: i32;
    a = 12;  // can only change once
    // a = 120; = error

    print!("{}", a);
}

#[test]
fn variable_multiple_declaration() {
    let (a, mut b, c): (i32, i64, f64) = (12, 12, 180.5);

    b = 120;
    print!("{} {} {}", a, b, c);
}

#[test]
fn variable_prefix_underscore() {
    let _name = "Rzfan03";
    let _ = 12;

    print!("Hello from Rust!");
}