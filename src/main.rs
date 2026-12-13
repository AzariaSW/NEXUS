mod bytecode;
mod ir;
mod lexer;
mod parser;
mod semantic;
mod vm;

use crate::ir::optimizer::optimize;
use bytecode::generator::BytecodeGenerator;
use bytecode::validator::BytecodeValidator;
use ir::formatter::format_program;
use ir::generator::IrGenerator;
use ir::validator::IrValidator;
use lexer::scanner::Scanner;
use parser::Parser;
use semantic::analyzer::Analyzer;
use vm::machine::VirtualMachine;

use std::fs::File;
use std::io::Write;
use std::process::ExitCode;

fn format_runtime_error(error: &vm::error::RuntimeError, source: &str, filename: &str) -> String {
    let line_number = error.source.span.start.line;
    let column = error.source.span.start.column;

    let Some(source_line) = source.lines().nth(line_number - 1) else {
        return error.to_string();
    };

    let line_number_width = line_number.to_string().len();

    let pointer = format!("{}^", " ".repeat(column.saturating_sub(1)));

    format!(
        "Runtime error: {}\n  --> {}:{}:{}\n\n{:>width$} | {}\n{:>width$} | {}",
        error.message,
        filename,
        line_number,
        column,
        line_number,
        source_line,
        "",
        pointer,
        width = line_number_width
    )
}

fn main() -> ExitCode {
    let mut exit_code = ExitCode::SUCCESS;
    // --------------------------------------------------------
    // READ SOURCE FILE
    // --------------------------------------------------------

    let mut args = std::env::args();

    let program_name = args.next().unwrap_or_else(|| "nexus".to_string());

    let Some(source_path) = args.next() else {
        eprintln!("Usage: {} <source-file.nxs>", program_name);
        return ExitCode::FAILURE;
    };

    if args.next().is_some() {
        eprintln!("Error: Too many arguments.");
        eprintln!("Usage: {} <source-file.nxs>", program_name);
        return ExitCode::FAILURE;
    }

    if std::path::Path::new(&source_path)
        .extension()
        .and_then(|extension| extension.to_str())
        != Some("nxs")
    {
        eprintln!("Error: Unsupported file extension. Expected a .nxs file.");
        return ExitCode::FAILURE;
    }

    let source = match std::fs::read_to_string(&source_path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("Error reading '{}': {}", source_path, error);
            return ExitCode::FAILURE;
        }
    };
    // --------------------------------------------------------
    // CREATE REPORT FILES
    // --------------------------------------------------------

    let source_file = std::path::Path::new(&source_path);

    let source_stem = source_file
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("nexus");

    let lexer_report_path = source_file.with_file_name(format!("{}_lexer.txt", source_stem));

    let parser_report_path = source_file.with_file_name(format!("{}_parser.txt", source_stem));

    let semantic_report_path = source_file.with_file_name(format!("{}_semantic.txt", source_stem));

    let ir_report_path = source_file.with_file_name(format!("{}_ir.txt", source_stem));

    let bytecode_report_path = source_file.with_file_name(format!("{}_bytecode.txt", source_stem));

    let mut lexer_file = File::create(&lexer_report_path).expect("Failed to create lexer report");

    let mut parser_file =
        File::create(&parser_report_path).expect("Failed to create parser report");

    let mut semantic_file =
        File::create(&semantic_report_path).expect("Failed to create semantic report");

    let mut ir_file = File::create(&ir_report_path).expect("Failed to create IR report");

    let mut bytecode_file =
        File::create(&bytecode_report_path).expect("Failed to create bytecode report");

    writeln!(
        bytecode_file,
        "========== BYTECODE GENERATION AND VALIDATION =========="
    )
    .expect("Failed to write to bytecode.txt");

    writeln!(
        bytecode_file,
        "Bytecode generation runs after successful optimized IR validation.\n"
    )
    .expect("Failed to write to bytecode.txt");

    writeln!(ir_file, "========== INTERMEDIATE REPRESENTATION ==========")
        .expect("Failed to write to ir.txt");

    // --------------------------------------------------------
    // LEXICAL ANALYSIS
    // --------------------------------------------------------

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
            .expect("Failed to write lexical summary");
    } else {
        writeln!(
            lexer_file,
            "\nLexical analysis completed with {} error(s).",
            lexical_error_count
        )
        .expect("Failed to write lexical summary");
    }

    // --------------------------------------------------------
    // SYNTAX ANALYSIS
    // --------------------------------------------------------

    let mut parser = Parser::new(scan_result.tokens);
    let program = parser.parse_program();

    writeln!(parser_file, "========== ABSTRACT SYNTAX TREE ==========")
        .expect("Failed to write to parser.txt");

    writeln!(parser_file, "{:#?}", program).expect("Failed to write AST");

    writeln!(parser_file, "\n========== PARSER ERRORS ==========")
        .expect("Failed to write to parser.txt");

    let parser_error_count = parser.errors().len();

    for error in parser.errors() {
        writeln!(parser_file, "{:#?}", error).expect("Failed to write parser error");
    }

    if parser_error_count == 0 {
        writeln!(parser_file, "\nParsing completed successfully!")
            .expect("Failed to write parser summary");
    } else {
        writeln!(
            parser_file,
            "\nParsing completed with {} error(s).",
            parser_error_count
        )
        .expect("Failed to write parser summary");
    }

    // --------------------------------------------------------
    // CHECK EARLIER COMPILER STAGES
    // --------------------------------------------------------

    if lexical_error_count > 0 || parser_error_count > 0 {
        exit_code = ExitCode::FAILURE;

        writeln!(semantic_file, "========== SEMANTIC ANALYSIS ==========")
            .expect("Failed to write to semantic.txt");

        writeln!(semantic_file, "Semantic analysis skipped.")
            .expect("Failed to write to semantic.txt");

        writeln!(ir_file, "IR generation skipped.").expect("Failed to write to ir.txt");

        if lexical_error_count > 0 {
            writeln!(
                semantic_file,
                "Reason: {} lexical error(s).",
                lexical_error_count
            )
            .expect("Failed to write to semantic.txt");

            writeln!(ir_file, "Reason: lexical analysis failed.")
                .expect("Failed to write to ir.txt");
        }

        if parser_error_count > 0 {
            writeln!(
                semantic_file,
                "Reason: {} syntax error(s).",
                parser_error_count
            )
            .expect("Failed to write to semantic.txt");

            writeln!(ir_file, "Reason: syntax analysis failed.")
                .expect("Failed to write to ir.txt");
        }

        println!("Semantic analysis skipped due to earlier errors.");
        println!("IR generation skipped due to earlier errors.");
    } else {
        // ----------------------------------------------------
        // SEMANTIC ANALYSIS
        // ----------------------------------------------------

        writeln!(semantic_file, "========== SEMANTIC ANALYSIS ==========")
            .expect("Failed to write to semantic.txt");

        let result = Analyzer::new().analyze(&program);

        if !result.errors.is_empty() {
            exit_code = ExitCode::FAILURE;
        }
        // ----------------------------------------------------
        // SYMBOL TABLE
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
        // RESOLVED REFERENCES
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
        // SEMANTIC SUMMARY
        // ----------------------------------------------------

        if result.errors.is_empty() {
            writeln!(semantic_file, "\nSemantic analysis completed successfully!")
                .expect("Failed to write semantic summary");

            println!("Semantic analysis completed successfully!");
        } else {
            writeln!(
                semantic_file,
                "\nSemantic analysis completed with {} error(s).",
                result.errors.len()
            )
            .expect("Failed to write semantic summary");

            println!(
                "Semantic analysis completed with {} error(s).",
                result.errors.len()
            );
        }

        // ----------------------------------------------------
        // INTERMEDIATE REPRESENTATION GENERATION
        // ----------------------------------------------------

        if !result.errors.is_empty() {
            writeln!(
                ir_file,
                "IR generation skipped because semantic analysis failed."
            )
            .expect("Failed to write to ir.txt");

            println!("IR generation skipped due to semantic errors.");
        } else {
            let mut ir_result = IrGenerator::new(&result).generate_program(&program);

            // ----------------------------------------------------
            // IR GENERATION
            // ----------------------------------------------------

            writeln!(
                ir_file,
                "\n========== GENERATED THREE-ADDRESS CODE =========="
            )
            .expect("Failed to write to ir.txt");

            let generated_ir = format_program(&ir_result.program);

            write!(ir_file, "{}", generated_ir).expect("Failed to write generated TAC");

            writeln!(ir_file, "\n========== IR GENERATION ERRORS ==========")
                .expect("Failed to write to ir.txt");

            for error in &ir_result.errors {
                writeln!(ir_file, "{}", error).expect("Failed to write IR error");
            }

            if !ir_result.errors.is_empty() {
                exit_code = ExitCode::FAILURE;
                writeln!(
                    ir_file,
                    "\nIR generation completed with {} error(s).",
                    ir_result.errors.len()
                )
                .expect("Failed to write IR summary");

                println!(
                    "IR generation completed with {} error(s).",
                    ir_result.errors.len()
                );

                println!("IR validation and optimization skipped.");
            } else {
                writeln!(ir_file, "\nIR generation completed successfully!")
                    .expect("Failed to write IR summary");

                println!("IR generation completed successfully!");

                // ------------------------------------------------
                // VALIDATE GENERATED IR
                // ------------------------------------------------

                writeln!(ir_file, "\n========== INITIAL IR VALIDATION ==========")
                    .expect("Failed to write to ir.txt");

                let initial_validation_errors = IrValidator::validate(&ir_result.program, &result);

                for error in &initial_validation_errors {
                    writeln!(ir_file, "{}", error).expect("Failed to write validation error");
                }

                if !initial_validation_errors.is_empty() {
                    exit_code = ExitCode::FAILURE;

                    writeln!(
                        ir_file,
                        "\nInitial IR validation failed with {} error(s).",
                        initial_validation_errors.len()
                    )
                    .expect("Failed to write validation summary");

                    println!(
                        "Initial IR validation failed with {} error(s).",
                        initial_validation_errors.len()
                    );

                    println!("IR optimization skipped.");
                } else {
                    writeln!(ir_file, "Initial IR validation completed successfully!")
                        .expect("Failed to write validation summary");

                    println!("Initial IR validation completed successfully!");

                    // --------------------------------------------
                    // IR OPTIMIZATION
                    // --------------------------------------------

                    let optimization_stats = optimize(&mut ir_result.program);

                    writeln!(ir_file, "\n========== OPTIMIZATION SUMMARY ==========")
                        .expect("Failed to write optimization summary");

                    writeln!(
                        ir_file,
                        "Constant folding: {} instruction(s) optimized",
                        optimization_stats.constant_folding
                    )
                    .expect("Failed to write optimization statistics");

                    writeln!(
                        ir_file,
                        "Constant propagation: {} operand(s) replaced",
                        optimization_stats.constant_propagation
                    )
                    .expect("Failed to write optimization statistics");

                    writeln!(
                        ir_file,
                        "Dead code elimination: {} instruction(s) removed",
                        optimization_stats.dead_code_elimination
                    )
                    .expect("Failed to write optimization statistics");

                    println!(
                        "Constant folding: {} instruction(s) optimized",
                        optimization_stats.constant_folding
                    );

                    println!(
                        "Constant propagation: {} operand(s) replaced",
                        optimization_stats.constant_propagation
                    );

                    println!(
                        "Dead code elimination: {} instruction(s) removed",
                        optimization_stats.dead_code_elimination
                    );

                    // --------------------------------------------
                    // OUTPUT OPTIMIZED IR
                    // --------------------------------------------

                    writeln!(
                        ir_file,
                        "\n========== OPTIMIZED THREE-ADDRESS CODE =========="
                    )
                    .expect("Failed to write optimized IR heading");

                    let optimized_ir = format_program(&ir_result.program);

                    write!(ir_file, "{}", optimized_ir).expect("Failed to write optimized IR");

                    // --------------------------------------------
                    // VALIDATE OPTIMIZED IR
                    // --------------------------------------------

                    writeln!(ir_file, "\n========== OPTIMIZED IR VALIDATION ==========")
                        .expect("Failed to write optimized validation heading");

                    let optimized_validation_errors =
                        IrValidator::validate(&ir_result.program, &result);

                    for error in &optimized_validation_errors {
                        writeln!(ir_file, "{}", error)
                            .expect("Failed to write optimized validation error");
                    }

                    if optimized_validation_errors.is_empty() {
                        writeln!(ir_file, "Optimized IR validation completed successfully!")
                            .expect("Failed to write optimized validation summary");

                        println!("Optimized IR validation completed successfully!");

                        // ------------------------------------------------
                        // BYTECODE GENERATION
                        // ------------------------------------------------

                        writeln!(bytecode_file, "\n========== GENERATED BYTECODE ==========")
                            .expect("Failed to write bytecode heading");

                        let bytecode_result =
                            BytecodeGenerator::new().generate(&ir_result.program, &result);

                        // ------------------------------------------------
                        // BYTECODE GENERATION ERRORS
                        // ------------------------------------------------

                        writeln!(
                            bytecode_file,
                            "\n========== BYTECODE GENERATION ERRORS =========="
                        )
                        .expect("Failed to write bytecode errors heading");

                        for error in &bytecode_result.errors {
                            writeln!(bytecode_file, "{}", error)
                                .expect("Failed to write bytecode generation error");
                        }

                        if !bytecode_result.errors.is_empty() {
                            exit_code = ExitCode::FAILURE;

                            writeln!(
                                bytecode_file,
                                "\nBytecode generation failed with {} error(s).",
                                bytecode_result.errors.len()
                            )
                            .expect("Failed to write bytecode generation summary");

                            println!(
                                "Bytecode generation failed with {} error(s).",
                                bytecode_result.errors.len()
                            );
                        } else if let Some(bytecode_program) = bytecode_result.program.as_ref() {
                            writeln!(bytecode_file, "Bytecode generation completed successfully!")
                                .expect("Failed to write bytecode generation summary");

                            println!("Bytecode generation completed successfully!");

                            // ------------------------------------------------
                            // BYTECODE STORAGE SLOTS
                            // ------------------------------------------------

                            writeln!(
                                bytecode_file,
                                "\n========== BYTECODE STORAGE SLOTS =========="
                            )
                            .expect("Failed to write bytecode slots heading");

                            for slot in &bytecode_program.slots {
                                writeln!(bytecode_file, "{:#?}", slot)
                                    .expect("Failed to write bytecode slot");
                            }

                            // ------------------------------------------------
                            // BYTECODE INSTRUCTIONS
                            // ------------------------------------------------

                            writeln!(
                                bytecode_file,
                                "\n========== BYTECODE INSTRUCTIONS =========="
                            )
                            .expect("Failed to write bytecode instructions heading");

                            for (index, instruction) in
                                bytecode_program.instructions.iter().enumerate()
                            {
                                writeln!(bytecode_file, "{}: {:#?}", index, instruction)
                                    .expect("Failed to write bytecode instruction");
                            }

                            // ------------------------------------------------
                            // BYTECODE VALIDATION
                            // ------------------------------------------------

                            writeln!(bytecode_file, "\n========== BYTECODE VALIDATION ==========")
                                .expect("Failed to write bytecode validation heading");

                            let bytecode_validation_errors =
                                BytecodeValidator::validate(bytecode_program);

                            for error in &bytecode_validation_errors {
                                writeln!(bytecode_file, "{}", error)
                                    .expect("Failed to write bytecode validation error");
                            }

                            if bytecode_validation_errors.is_empty() {
                                writeln!(
                                    bytecode_file,
                                    "\nBytecode validation completed successfully!"
                                )
                                .expect("Failed to write bytecode validation summary");

                                println!("Bytecode validation completed successfully!");

                                // ------------------------------------------------
                                // VIRTUAL MACHINE EXECUTION
                                // ------------------------------------------------

                                writeln!(bytecode_file, "\n========== VM EXECUTION ==========")
                                    .expect("Failed to write VM execution heading");

                                let mut vm = VirtualMachine::new(bytecode_program);

                                match vm.run() {
                                    Ok(()) => {
                                        writeln!(
                                            bytecode_file,
                                            "VM execution completed successfully!"
                                        )
                                        .expect("Failed to write VM execution status");

                                        writeln!(bytecode_file, "\nProgram output:")
                                            .expect("Failed to write VM output heading");

                                        println!("\n========== PROGRAM OUTPUT ==========");

                                        for line in vm.output() {
                                            writeln!(bytecode_file, "{}", line)
                                                .expect("Failed to write program output");

                                            println!("{}", line);
                                        }

                                        println!("\nVM execution completed successfully!");
                                    }

                                    Err(error) => {
                                        exit_code = ExitCode::FAILURE;

                                        let formatted_error =
                                            format_runtime_error(&error, &source, &source_path);

                                        writeln!(
                                            bytecode_file,
                                            "\nVM execution failed:\n{}",
                                            formatted_error
                                        )
                                        .expect("Failed to write VM runtime error");

                                        eprintln!("{}", formatted_error);
                                    }
                                }
                            } else {
                                exit_code = ExitCode::FAILURE;

                                writeln!(
                                    bytecode_file,
                                    "\nBytecode validation failed with {} error(s).",
                                    bytecode_validation_errors.len()
                                )
                                .expect("Failed to write bytecode validation summary");

                                println!(
                                    "Bytecode validation failed with {} error(s).",
                                    bytecode_validation_errors.len()
                                );
                            }
                        } else {
                            writeln!(
                                bytecode_file,
                                "\nBytecode generation returned no program despite reporting no errors."
                            ).expect("Failed to write bytecode generation status");

                            println!("Bytecode generation did not produce a program.");
                        }
                    } else {
                        exit_code = ExitCode::FAILURE;

                        writeln!(
                            ir_file,
                            "Optimized IR validation failed with {} error(s).",
                            optimized_validation_errors.len()
                        )
                        .expect("Failed to write optimized validation summary");

                        println!(
                            "Optimized IR validation failed with {} error(s).",
                            optimized_validation_errors.len()
                        );
                    }
                }
            }
        }
    }

    // --------------------------------------------------------
    // FINAL REPORT
    // --------------------------------------------------------

    println!("\nCompiler reports generated:");
    println!("  {}", lexer_report_path.display());
    println!("  {}", parser_report_path.display());
    println!("  {}", semantic_report_path.display());
    println!("  {}", ir_report_path.display());
    println!("  {}", bytecode_report_path.display());

    exit_code
}
