use std::io::Read;

fn main() {
    let mut call = String::new();
    // If the input cannot be read, `call` stays empty, and the answer to that is deny.
    std::io::stdin().read_to_string(&mut call).ok();
    println!("{}", guard::answer(&call));
}
