mod lexer;

use lexer::scanner::Scanner;

fn main() {
    let source = "let age = 20;";

    let mut scanner = Scanner::new(source);

    match scanner.scan_tokens() {
        Ok(tokens) => {
            for token in tokens {
                println!("{:?}", token);
            }
        }

        Err(error) => {
            eprintln!("Lexer error: {}", error);
        }
    }
}