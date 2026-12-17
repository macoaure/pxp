mod commands;

fn main() {
    if let Err((code, message)) = commands::run() {
        eprintln!("{message}");
        std::process::exit(code);
    }
}
