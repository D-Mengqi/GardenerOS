#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{get_time, yield_};

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("========================================");
    println!("ID: 24301091");
    let start = get_time();
    while get_time() - start < 500 {
        yield_();
    }
    println!("My App exited with code 0!");
    println!("========================================");
    0
}