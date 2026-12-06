mod lexer;

use lexer::scanner::Scanner;

fn main() {
    let source = "let message = 'Hello\n\"NEXUS\"';";

    let mut scanner = Scanner::new(source);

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
