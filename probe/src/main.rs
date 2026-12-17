// Minimal line server: read one request per line on stdin, answer an empty layout on stdout.
// No dependencies, so it builds offline with nothing from the crate cache.
use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut w = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let _ = line;
        let _ = w.write_all(b"{\"variables\": []}\n");
        let _ = w.flush();
    }
}
