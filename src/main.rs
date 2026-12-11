mod lexer;
mod parser;
mod semantic;
mod ir;

use lexer::scanner::Scanner;
use parser::Parser;
use semantic::analyzer::Analyzer;

use std::fs::File;
use std::io::Write;

fn main() {
    // --------------------------------------------------------
    // READ SOURCE FILE
    // --------------------------------------------------------

    let source = match std::fs::read_to_string("test.nxs") {
        Ok(source) => source,
        Err(error) => {
            eprintln!("Error reading test.nxs: {}", error);
            return;
        }
    };

    // --------------------------------------------------------
    // LEXICAL ANALYSIS
    // --------------------------------------------------------

    let mut lexer_file = File::create("lexer.txt").expect("Failed to create lexer.txt");

    let mut scanner = Scanner::new(&source);
    let scan_result = scanner.scan_tokens();

    writeln!(lexer_file, "========== TOKENS ==========").expect("Failed to write to lexer.txt");

    for token in &scan_result.tokens {
        writeln!(lexer_file, "{:?}", token).expect("Failed to write token");
    }

    writeln!(lexer_file, "\n========== LEXICAL ERRORS ==========")
        .expect("Failed to write to lexer.txt");

    for error in &scan_result.errors {
        writeln!(lexer_file, "{}", error).expect("Failed to write lexical error");
    }

    let lexical_error_count = scan_result.errors.len();

    if lexical_error_count == 0 {
        writeln!(lexer_file, "\nLexical analysis completed successfully!")
            .expect("Failed to write to lexer.txt");
    } else {
        writeln!(
            lexer_file,
            "\nLexical analysis completed with {} error(s).",
            lexical_error_count
        )
        .expect("Failed to write to lexer.txt");
    }

    // --------------------------------------------------------
    // SYNTAX ANALYSIS
    // --------------------------------------------------------

    let mut parser_file = File::create("parser.txt").expect("Failed to create parser.txt");

    let mut parser = Parser::new(scan_result.tokens);
    let program = parser.parse_program();

    writeln!(parser_file, "========== ABSTRACT SYNTAX TREE ==========")
        .expect("Failed to write to parser.txt");

    writeln!(parser_file, "{:#?}", program).expect("Failed to write AST");

    writeln!(parser_file, "\n========== PARSER ERRORS ==========")
        .expect("Failed to write to parser.txt");

    for error in parser.errors() {
        writeln!(parser_file, "{:#?}", error).expect("Failed to write parser error");
    }

    let parser_error_count = parser.errors().len();

    if parser_error_count == 0 {
        writeln!(parser_file, "\nParsing completed successfully!")
            .expect("Failed to write to parser.txt");
    } else {
        writeln!(
            parser_file,
            "\nParsing completed with {} error(s).",
            parser_error_count
        )
        .expect("Failed to write to parser.txt");
    }

    // --------------------------------------------------------
    // SEMANTIC ANALYSIS
    // --------------------------------------------------------

    let mut semantic_file = File::create("semantic.txt").expect("Failed to create semantic.txt");

    writeln!(semantic_file, "========== SEMANTIC ANALYSIS ==========")
        .expect("Failed to write to semantic.txt");

    // Do not analyze an AST if an earlier compiler stage failed.
    if lexical_error_count > 0 || parser_error_count > 0 {
        writeln!(semantic_file, "Semantic analysis skipped.")
            .expect("Failed to write to semantic.txt");

        if lexical_error_count > 0 {
            writeln!(
                semantic_file,
                "Reason: {} lexical error(s).",
                lexical_error_count
            )
            .expect("Failed to write to semantic.txt");
        }

        if parser_error_count > 0 {
            writeln!(
                semantic_file,
                "Reason: {} syntax error(s).",
                parser_error_count
            )
            .expect("Failed to write to semantic.txt");
        }

        println!("Semantic analysis skipped due to earlier errors.");
    } else {
        let result = Analyzer::new().analyze(&program);

        // ----------------------------------------------------
        // SYMBOLS
        // ----------------------------------------------------

        writeln!(semantic_file, "\n========== SYMBOL TABLE ==========")
            .expect("Failed to write to semantic.txt");

        for symbol in &result.symbols {
            writeln!(
                semantic_file,
                "Symbol ID: {:?} | Name: {} | Type: {:?} | Scope: {:?} | Line: {} | Column: {}",
                symbol.id,
                symbol.name,
                symbol.ty,
                symbol.scope_id,
                symbol.declared_at.start.line,
                symbol.declared_at.start.column
            )
            .expect("Failed to write symbol");
        }

        // ----------------------------------------------------
        // SCOPES
        // ----------------------------------------------------

        writeln!(semantic_file, "\n========== SCOPES ==========")
            .expect("Failed to write to semantic.txt");

        for scope in &result.scopes {
            writeln!(
                semantic_file,
                "Scope {:?} | Parent: {:?} | Children: {:?}",
                scope.id, scope.parent, scope.children
            )
            .expect("Failed to write scope");
        }

        // ----------------------------------------------------
        // EXPRESSION TYPES
        // ----------------------------------------------------

        writeln!(semantic_file, "\n========== EXPRESSION TYPES ==========")
            .expect("Failed to write to semantic.txt");

        let mut expression_types: Vec<_> = result.expression_types.iter().collect();

        expression_types.sort_by_key(|(node_id, _)| node_id.0);

        for (node_id, ty) in expression_types {
            writeln!(semantic_file, "Node {:?} -> {:?}", node_id, ty)
                .expect("Failed to write expression type");
        }

        // ----------------------------------------------------
        // RESOLVED SYMBOLS
        // ----------------------------------------------------

        writeln!(semantic_file, "\n========== RESOLVED REFERENCES ==========")
            .expect("Failed to write to semantic.txt");

        let mut resolved_symbols: Vec<_> = result.resolved_symbols.iter().collect();

        resolved_symbols.sort_by_key(|(node_id, _)| node_id.0);

        for (node_id, symbol_id) in resolved_symbols {
            writeln!(
                semantic_file,
                "Node {:?} -> Symbol {:?}",
                node_id, symbol_id
            )
            .expect("Failed to write resolved symbol");
        }

        // ----------------------------------------------------
        // SEMANTIC EVENTS
        // ----------------------------------------------------

        writeln!(semantic_file, "\n========== SEMANTIC EVENTS ==========")
            .expect("Failed to write to semantic.txt");

        for event in &result.events {
            writeln!(semantic_file, "{:#?}", event).expect("Failed to write semantic event");
        }

        // ----------------------------------------------------
        // SEMANTIC ERRORS
        // ----------------------------------------------------

        writeln!(semantic_file, "\n========== SEMANTIC ERRORS ==========")
            .expect("Failed to write to semantic.txt");

        for error in &result.errors {
            writeln!(
                semantic_file,
                "Line {}, Column {} | Node {:?} | {}",
                error.span.start.line, error.span.start.column, error.node_id, error
            )
            .expect("Failed to write semantic error");
        }

        // ----------------------------------------------------
        // SUMMARY
        // ----------------------------------------------------

        if result.errors.is_empty() {
            writeln!(semantic_file, "\nSemantic analysis completed successfully!")
                .expect("Failed to write summary");

            println!("Semantic analysis completed successfully!");
        } else {
            writeln!(
                semantic_file,
                "\nSemantic analysis completed with {} error(s).",
                result.errors.len()
            )
            .expect("Failed to write summary");

            println!(
                "Semantic analysis completed with {} error(s).",
                result.errors.len()
            );
        }
    }

    println!("\nCompiler analysis reports generated:");
    println!("  lexer.txt");
    println!("  parser.txt");
    println!("  semantic.txt");
}
