mod lexer;
mod parser;
mod semantic;

use lexer::scanner::Scanner;
use parser::Parser;
use std::fs::File;
use std::io::Write;

fn main() {
    let source = match std::fs::read_to_string("test.nxs") {
        Ok(source) => source,
        Err(error) => {
            eprintln!("Error reading test.nxs: {}", error);
            return;
        }
    };
    let mut parser_file = File::create("parser.txt").expect("Failed to create parser.txt");

    let mut lexer_file = File::create("lexer.txt").expect("Failed to create lexer.txt");

    let mut scanner = Scanner::new(&source);
    let result = scanner.scan_tokens();

    writeln!(lexer_file, "========== TOKENS ==========").expect("Failed to write to lexer.txt");

    for token in &result.tokens {
        writeln!(lexer_file, "{:?}", token).expect("Failed to write token to lexer.txt");
    }

    writeln!(lexer_file, "\n========== LEXICAL ERRORS ==========")
        .expect("Failed to write to lexer.txt");

    for error in &result.errors {
        writeln!(lexer_file, "{}", error).expect("Failed to write error to lexer.txt");
    }

    if result.errors.is_empty() {
        writeln!(lexer_file, "\nLexical analysis completed successfully!")
            .expect("Failed to write to lexer.txt");
    } else {
        writeln!(
            lexer_file,
            "\nLexical analysis completed with {} error(s).",
            result.errors.len()
        )
        .expect("Failed to write to lexer.txt");
    }

    let mut parser = Parser::new(result.tokens);

    let program = parser.parse_program();

    writeln!(parser_file, "{:#?}", program).expect("Failed to write to parser.txt");

    for error in parser.errors() {
        writeln!(parser_file, "{:#?}", error).expect("Failed to write error to parser.txt");
    }
}
