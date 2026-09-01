#![forbid(unsafe_code)]

use std::io;

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    if let Err(error) = anvl_service::serve(
        &mut stdin.lock(),
        &mut stdout.lock(),
        anvl_service::ServiceLimits::default(),
    ) {
        eprintln!("anvl-service stopped: {}", error.code());
        std::process::exit(1);
    }
}
