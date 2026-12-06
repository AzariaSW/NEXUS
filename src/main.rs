mod lexer;

use lexer::scanner::Scanner;

fn main() {
    let source = match std::fs::read_to_string("test.nxs") {
        Ok(source) => source,
        Err(error) => {
            eprintln!("Error reading test.nxs: {}", error);
            return;
        }
    };

    let mut scanner = Scanner::new(&source);
    let result = scanner.scan_tokens();

    println!("========== TOKENS ==========");

    for token in &result.tokens {
        println!("{:?}", token);
    }

    println!("\n========== LEXICAL ERRORS ==========");

    for error in &result.errors {
        eprintln!("{}", error);
    }

    if result.errors.is_empty() {
        println!("\nLexical analysis completed successfully!");
    } else {
        println!(
            "\nLexical analysis completed with {} error(s).",
            result.errors.len()
        );
    }
}