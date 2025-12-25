pub mod args;
pub mod number;
pub mod serialization;

fn main() {
    tracing_subscriber::fmt()
        .with_line_number(false)
        .with_level(false)
        .with_target(false)
        .without_time()
        .init();
    args::execute();
}
