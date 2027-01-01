fn main() {
    if let Err(error) = vfa_desktop::run(std::env::args_os().skip(1)) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
