fn main() {
    if let Err(error) = cli::frontend::run(cli::frontend::FrontendOptions::standalone()) {
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}
