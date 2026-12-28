/*
fn main() {
    let x = 5;
    println!("The value of x is: {}", x);
    x = 6;
    println!("The value of x is: {}", x);
}
*/
//以上程序输出报错为 *error[E0384]: cannot assign twice to immutable variable `x`*
fn main() {
    let mut x = 5;
    println!("The value of x is: {}", x);
    x = 6;
    println!("The value of x is: {}", x);
}
//以上输出结果为The value of x is: 5；The value of x is: 6
