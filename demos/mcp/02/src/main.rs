//! The program that an agent starts. What it can do is in `lib.rs`.

fn main() -> std::io::Result<()> {
    plates::server().serve(std::io::stdin().lock(), std::io::stdout())
}
