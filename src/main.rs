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
use std::path::Path;
use std::process::ExitCode;

struct ReportStatus {
    first_error: Option<String>,
}

impl ReportStatus {
    fn new() -> Self {
        Self { first_error: None }
    }

    fn record(&mut self, context: &str, error: std::io::Error) {
        if self.first_error.is_none() {
            self.first_error = Some(format!("{}: {}", context, error));
        }
    }

    fn has_errors(&self) -> bool {
        self.first_error.is_some()
    }
}

trait ReportWriteExt {
    fn report(self, context: &str, status: &mut ReportStatus);
}

impl<T> ReportWriteExt for std::io::Result<T> {
    fn report(self, context: &str, status: &mut ReportStatus) {
        if let Err(error) = self {
            status.record(context, error);
        }
    }
}

fn create_report_file(path: &Path, label: &str) -> Result<File, String> {
    File::create(path).map_err(|error| {
        format!(
            "Error creating {} report '{}': {}",
            label,
            path.display(),
            error
        )
    })
}

macro_rules! open_report {
    ($path:expr, $label:expr) => {
        match create_report_file($path, $label) {
            Ok(file) => file,
            Err(error) => {
                eprintln!("{}", error);
                return ExitCode::FAILURE;
            }
        }
    };
}

fn format_runtime_error(error: &vm::error::RuntimeError, source: &str, filename: &str) -> String {
    let line_number = error.source.span.start.line;
    let column = error.source.span.start.column;

    let Some(source_line) = line_number
        .checked_sub(1)
        .and_then(|index| source.lines().nth(index))
    else {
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

#[derive(Debug, PartialEq, Eq)]
enum CliAction {
    Help,
    Version,
    Run(String),
}

fn parse_cli_args(args: &[String]) -> Result<CliAction, String> {
    match args {
        [] => {
            Err("No source file provided.\nUse 'nexus --help' for usage information.".to_string())
        }

        [arg] if arg == "--help" || arg == "-h" => Ok(CliAction::Help),

        [arg] if arg == "--version" || arg == "-V" => Ok(CliAction::Version),

        [arg] if arg == "run" => {
            Err("Missing source file. Usage: nexus run <source-file.nxs>".to_string())
        }

        [arg] if arg.starts_with('-') => Err(format!(
            "Unknown option '{}'. Use 'nexus --help' for usage information.",
            arg
        )),

        [arg] => Ok(CliAction::Run(arg.clone())),

        [command, source] if command == "run" => Ok(CliAction::Run(source.clone())),

        [command, ..] if command == "run" => {
            Err("Too many arguments. Usage: nexus run <source-file.nxs>".to_string())
        }

        _ => Err("Too many arguments.\nUsage: nexus run <source-file.nxs>".to_string()),
    }
}

fn print_help(program_name: &str) {
    println!("NEXUS - Programming Language Compiler");
    println!();
    println!("USAGE:");
    println!("    {} run <source-file.nxs>", program_name);
    println!("    {} <source-file.nxs>", program_name);
    println!();
    println!("OPTIONS:");
    println!("    -h, --help       Display this help message");
    println!("    -V, --version    Display compiler version");
    println!();
    println!("EXAMPLES:");
    println!("    {} run program.nxs", program_name);
    println!("    {} program.nxs", program_name);
}

fn main() -> ExitCode {
    let mut exit_code = ExitCode::SUCCESS;
    // --------------------------------------------------------
    // READ SOURCE FILE
    // --------------------------------------------------------

    let program_name = std::env::args()
        .next()
        .and_then(|arg| {
            Path::new(&arg)
                .file_name()
                .and_then(|name| name.to_str())
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "nexus".to_string());

    let args: Vec<String> = std::env::args().skip(1).collect();

    let source_path = match parse_cli_args(&args) {
        Ok(CliAction::Help) => {
            print_help(&program_name);
            return ExitCode::SUCCESS;
        }

        Ok(CliAction::Version) => {
            println!("NEXUS {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }

        Ok(CliAction::Run(path)) => path,

        Err(error) => {
            eprintln!("Error: {}", error);
            return ExitCode::FAILURE;
        }
    };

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

    let source_file = Path::new(&source_path);

    let source_stem = source_file
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("nexus");

    // Create a dedicated report directory beside the source file.
    let report_dir = source_file.with_file_name(format!("{}_reports", source_stem));

    if let Err(error) = std::fs::create_dir_all(&report_dir) {
        eprintln!(
            "Error creating report directory '{}': {}",
            report_dir.display(),
            error
        );
        return ExitCode::FAILURE;
    }

    // Define report file paths inside the report directory.
    let lexer_report_path = report_dir.join(format!("{}_lexer.txt", source_stem));

    let parser_report_path = report_dir.join(format!("{}_parser.txt", source_stem));

    let semantic_report_path = report_dir.join(format!("{}_semantic.txt", source_stem));

    let ir_report_path = report_dir.join(format!("{}_ir.txt", source_stem));

    let bytecode_report_path = report_dir.join(format!("{}_bytecode.txt", source_stem));

    let mut lexer_file = open_report!(&lexer_report_path, "lexer");

    let mut parser_file = open_report!(&parser_report_path, "parser");

    let mut semantic_file = open_report!(&semantic_report_path, "semantic");

    let mut ir_file = open_report!(&ir_report_path, "IR");

    let mut bytecode_file = open_report!(&bytecode_report_path, "bytecode");

    let mut report_status = ReportStatus::new();

    writeln!(
        bytecode_file,
        "========== BYTECODE GENERATION AND VALIDATION =========="
    )
    .report("Failed to write to bytecode.txt", &mut report_status);

    writeln!(
        bytecode_file,
        "Bytecode generation runs after successful optimized IR validation.\n"
    )
    .report("Failed to write to bytecode.txt", &mut report_status);

    writeln!(ir_file, "========== INTERMEDIATE REPRESENTATION ==========")
        .report("Failed to write to ir.txt", &mut report_status);

    // --------------------------------------------------------
    // LEXICAL ANALYSIS
    // --------------------------------------------------------

    let mut scanner = Scanner::new(&source);
    let scan_result = scanner.scan_tokens();

    writeln!(lexer_file, "========== TOKENS ==========")
        .report("Failed to write to lexer.txt", &mut report_status);

    for token in &scan_result.tokens {
        writeln!(lexer_file, "{:?}", token).report("Failed to write token", &mut report_status);
    }

    writeln!(lexer_file, "\n========== LEXICAL ERRORS ==========")
        .report("Failed to write to lexer.txt", &mut report_status);

    for error in &scan_result.errors {
        writeln!(lexer_file, "{}", error)
            .report("Failed to write lexical error", &mut report_status);
    }

    let lexical_error_count = scan_result.errors.len();

    if lexical_error_count == 0 {
        writeln!(lexer_file, "\nLexical analysis completed successfully!")
            .report("Failed to write lexical summary", &mut report_status);
    } else {
        writeln!(
            lexer_file,
            "\nLexical analysis completed with {} error(s).",
            lexical_error_count
        )
        .report("Failed to write lexical summary", &mut report_status);
    }

    // --------------------------------------------------------
    // SYNTAX ANALYSIS
    // --------------------------------------------------------

    let mut parser = Parser::new(scan_result.tokens);
    let program = parser.parse_program();

    writeln!(parser_file, "========== ABSTRACT SYNTAX TREE ==========")
        .report("Failed to write to parser.txt", &mut report_status);

    writeln!(parser_file, "{:#?}", program).report("Failed to write AST", &mut report_status);

    writeln!(parser_file, "\n========== PARSER ERRORS ==========")
        .report("Failed to write to parser.txt", &mut report_status);

    let parser_error_count = parser.errors().len();

    for error in parser.errors() {
        writeln!(parser_file, "{:#?}", error)
            .report("Failed to write parser error", &mut report_status);
    }

    if parser_error_count == 0 {
        writeln!(parser_file, "\nParsing completed successfully!")
            .report("Failed to write parser summary", &mut report_status);
    } else {
        writeln!(
            parser_file,
            "\nParsing completed with {} error(s).",
            parser_error_count
        )
        .report("Failed to write parser summary", &mut report_status);
    }

    // --------------------------------------------------------
    // CHECK EARLIER COMPILER STAGES
    // --------------------------------------------------------

    if lexical_error_count > 0 || parser_error_count > 0 {
        exit_code = ExitCode::FAILURE;

        writeln!(semantic_file, "========== SEMANTIC ANALYSIS ==========")
            .report("Failed to write to semantic.txt", &mut report_status);

        writeln!(semantic_file, "Semantic analysis skipped.")
            .report("Failed to write to semantic.txt", &mut report_status);

        writeln!(ir_file, "IR generation skipped.")
            .report("Failed to write to ir.txt", &mut report_status);

        if lexical_error_count > 0 {
            writeln!(
                semantic_file,
                "Reason: {} lexical error(s).",
                lexical_error_count
            )
            .report("Failed to write to semantic.txt", &mut report_status);

            writeln!(ir_file, "Reason: lexical analysis failed.")
                .report("Failed to write to ir.txt", &mut report_status);
        }

        if parser_error_count > 0 {
            writeln!(
                semantic_file,
                "Reason: {} syntax error(s).",
                parser_error_count
            )
            .report("Failed to write to semantic.txt", &mut report_status);

            writeln!(ir_file, "Reason: syntax analysis failed.")
                .report("Failed to write to ir.txt", &mut report_status);
        }

        println!("Semantic analysis skipped due to earlier errors.");
        println!("IR generation skipped due to earlier errors.");
    } else {
        // ----------------------------------------------------
        // SEMANTIC ANALYSIS
        // ----------------------------------------------------

        writeln!(semantic_file, "========== SEMANTIC ANALYSIS ==========")
            .report("Failed to write to semantic.txt", &mut report_status);

        let result = Analyzer::new().analyze(&program);

        if !result.errors.is_empty() {
            exit_code = ExitCode::FAILURE;
        }
        // ----------------------------------------------------
        // SYMBOL TABLE
        // ----------------------------------------------------

        writeln!(semantic_file, "\n========== SYMBOL TABLE ==========")
            .report("Failed to write to semantic.txt", &mut report_status);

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
            .report("Failed to write symbol", &mut report_status);
        }

        // ----------------------------------------------------
        // SCOPES
        // ----------------------------------------------------

        writeln!(semantic_file, "\n========== SCOPES ==========")
            .report("Failed to write to semantic.txt", &mut report_status);

        for scope in &result.scopes {
            writeln!(
                semantic_file,
                "Scope {:?} | Parent: {:?} | Children: {:?}",
                scope.id, scope.parent, scope.children
            )
            .report("Failed to write scope", &mut report_status);
        }

        // ----------------------------------------------------
        // EXPRESSION TYPES
        // ----------------------------------------------------

        writeln!(semantic_file, "\n========== EXPRESSION TYPES ==========")
            .report("Failed to write to semantic.txt", &mut report_status);

        let mut expression_types: Vec<_> = result.expression_types.iter().collect();

        expression_types.sort_by_key(|(node_id, _)| node_id.0);

        for (node_id, ty) in expression_types {
            writeln!(semantic_file, "Node {:?} -> {:?}", node_id, ty)
                .report("Failed to write expression type", &mut report_status);
        }

        // ----------------------------------------------------
        // RESOLVED REFERENCES
        // ----------------------------------------------------

        writeln!(semantic_file, "\n========== RESOLVED REFERENCES ==========")
            .report("Failed to write to semantic.txt", &mut report_status);

        let mut resolved_symbols: Vec<_> = result.resolved_symbols.iter().collect();

        resolved_symbols.sort_by_key(|(node_id, _)| node_id.0);

        for (node_id, symbol_id) in resolved_symbols {
            writeln!(
                semantic_file,
                "Node {:?} -> Symbol {:?}",
                node_id, symbol_id
            )
            .report("Failed to write resolved symbol", &mut report_status);
        }

        // ----------------------------------------------------
        // SEMANTIC EVENTS
        // ----------------------------------------------------

        writeln!(semantic_file, "\n========== SEMANTIC EVENTS ==========")
            .report("Failed to write to semantic.txt", &mut report_status);

        for event in &result.events {
            writeln!(semantic_file, "{}", event)
                .report("Failed to write semantic event", &mut report_status);
        }

        // ----------------------------------------------------
        // SEMANTIC ERRORS
        // ----------------------------------------------------

        writeln!(semantic_file, "\n========== SEMANTIC ERRORS ==========")
            .report("Failed to write to semantic.txt", &mut report_status);

        for error in &result.errors {
            writeln!(
                semantic_file,
                "Line {}, Column {} | Node {:?} | {}",
                error.span.start.line, error.span.start.column, error.node_id, error
            )
            .report("Failed to write semantic error", &mut report_status);
        }

        // ----------------------------------------------------
        // SEMANTIC SUMMARY
        // ----------------------------------------------------

        if result.errors.is_empty() {
            writeln!(semantic_file, "\nSemantic analysis completed successfully!")
                .report("Failed to write semantic summary", &mut report_status);

            println!("Semantic analysis completed successfully!");
        } else {
            writeln!(
                semantic_file,
                "\nSemantic analysis completed with {} error(s).",
                result.errors.len()
            )
            .report("Failed to write semantic summary", &mut report_status);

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
            .report("Failed to write to ir.txt", &mut report_status);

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
            .report("Failed to write to ir.txt", &mut report_status);

            let generated_ir = format_program(&ir_result.program);

            write!(ir_file, "{}", generated_ir)
                .report("Failed to write generated TAC", &mut report_status);

            writeln!(ir_file, "\n========== IR GENERATION ERRORS ==========")
                .report("Failed to write to ir.txt", &mut report_status);

            for error in &ir_result.errors {
                writeln!(ir_file, "{}", error)
                    .report("Failed to write IR error", &mut report_status);
            }

            if !ir_result.errors.is_empty() {
                exit_code = ExitCode::FAILURE;
                writeln!(
                    ir_file,
                    "\nIR generation completed with {} error(s).",
                    ir_result.errors.len()
                )
                .report("Failed to write IR summary", &mut report_status);

                println!(
                    "IR generation completed with {} error(s).",
                    ir_result.errors.len()
                );

                println!("IR validation and optimization skipped.");
            } else {
                writeln!(ir_file, "\nIR generation completed successfully!")
                    .report("Failed to write IR summary", &mut report_status);

                println!("IR generation completed successfully!");

                // ------------------------------------------------
                // VALIDATE GENERATED IR
                // ------------------------------------------------

                writeln!(ir_file, "\n========== INITIAL IR VALIDATION ==========")
                    .report("Failed to write to ir.txt", &mut report_status);

                let initial_validation_errors = IrValidator::validate(&ir_result.program, &result);

                for error in &initial_validation_errors {
                    writeln!(ir_file, "{}", error)
                        .report("Failed to write validation error", &mut report_status);
                }

                if !initial_validation_errors.is_empty() {
                    exit_code = ExitCode::FAILURE;

                    writeln!(
                        ir_file,
                        "\nInitial IR validation failed with {} error(s).",
                        initial_validation_errors.len()
                    )
                    .report("Failed to write validation summary", &mut report_status);

                    println!(
                        "Initial IR validation failed with {} error(s).",
                        initial_validation_errors.len()
                    );

                    println!("IR optimization skipped.");
                } else {
                    writeln!(ir_file, "Initial IR validation completed successfully!")
                        .report("Failed to write validation summary", &mut report_status);

                    println!("Initial IR validation completed successfully!");

                    // --------------------------------------------
                    // IR OPTIMIZATION
                    // --------------------------------------------

                    let optimization_stats = optimize(&mut ir_result.program);

                    writeln!(ir_file, "\n========== OPTIMIZATION SUMMARY ==========")
                        .report("Failed to write optimization summary", &mut report_status);

                    writeln!(
                        ir_file,
                        "Constant folding: {} instruction(s) optimized",
                        optimization_stats.constant_folding
                    )
                    .report(
                        "Failed to write optimization statistics",
                        &mut report_status,
                    );

                    writeln!(
                        ir_file,
                        "Constant propagation: {} operand(s) replaced",
                        optimization_stats.constant_propagation
                    )
                    .report(
                        "Failed to write optimization statistics",
                        &mut report_status,
                    );

                    writeln!(
                        ir_file,
                        "Dead code elimination: {} instruction(s) removed",
                        optimization_stats.dead_code_elimination
                    )
                    .report(
                        "Failed to write optimization statistics",
                        &mut report_status,
                    );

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
                    .report("Failed to write optimized IR heading", &mut report_status);

                    let optimized_ir = format_program(&ir_result.program);

                    write!(ir_file, "{}", optimized_ir)
                        .report("Failed to write optimized IR", &mut report_status);

                    // --------------------------------------------
                    // VALIDATE OPTIMIZED IR
                    // --------------------------------------------

                    writeln!(ir_file, "\n========== OPTIMIZED IR VALIDATION ==========").report(
                        "Failed to write optimized validation heading",
                        &mut report_status,
                    );

                    let optimized_validation_errors =
                        IrValidator::validate(&ir_result.program, &result);

                    for error in &optimized_validation_errors {
                        writeln!(ir_file, "{}", error).report(
                            "Failed to write optimized validation error",
                            &mut report_status,
                        );
                    }

                    if optimized_validation_errors.is_empty() {
                        writeln!(ir_file, "Optimized IR validation completed successfully!")
                            .report(
                                "Failed to write optimized validation summary",
                                &mut report_status,
                            );

                        println!("Optimized IR validation completed successfully!");

                        // ------------------------------------------------
                        // BYTECODE GENERATION
                        // ------------------------------------------------

                        writeln!(bytecode_file, "\n========== GENERATED BYTECODE ==========")
                            .report("Failed to write bytecode heading", &mut report_status);

                        let bytecode_result =
                            BytecodeGenerator::new().generate(&ir_result.program, &result);

                        // ------------------------------------------------
                        // BYTECODE GENERATION ERRORS
                        // ------------------------------------------------

                        writeln!(
                            bytecode_file,
                            "\n========== BYTECODE GENERATION ERRORS =========="
                        )
                        .report(
                            "Failed to write bytecode errors heading",
                            &mut report_status,
                        );

                        for error in &bytecode_result.errors {
                            writeln!(bytecode_file, "{}", error).report(
                                "Failed to write bytecode generation error",
                                &mut report_status,
                            );
                        }

                        if !bytecode_result.errors.is_empty() {
                            exit_code = ExitCode::FAILURE;

                            writeln!(
                                bytecode_file,
                                "\nBytecode generation failed with {} error(s).",
                                bytecode_result.errors.len()
                            )
                            .report(
                                "Failed to write bytecode generation summary",
                                &mut report_status,
                            );

                            println!(
                                "Bytecode generation failed with {} error(s).",
                                bytecode_result.errors.len()
                            );
                        } else if let Some(bytecode_program) = bytecode_result.program.as_ref() {
                            writeln!(bytecode_file, "Bytecode generation completed successfully!")
                                .report(
                                    "Failed to write bytecode generation summary",
                                    &mut report_status,
                                );

                            println!("Bytecode generation completed successfully!");

                            // ------------------------------------------------
                            // BYTECODE STORAGE SLOTS
                            // ------------------------------------------------

                            writeln!(
                                bytecode_file,
                                "\n========== BYTECODE STORAGE SLOTS =========="
                            )
                            .report("Failed to write bytecode slots heading", &mut report_status);

                            for slot in &bytecode_program.slots {
                                writeln!(bytecode_file, "{:#?}", slot)
                                    .report("Failed to write bytecode slot", &mut report_status);
                            }

                            // ------------------------------------------------
                            // BYTECODE INSTRUCTIONS
                            // ------------------------------------------------

                            writeln!(
                                bytecode_file,
                                "\n========== BYTECODE INSTRUCTIONS =========="
                            )
                            .report(
                                "Failed to write bytecode instructions heading",
                                &mut report_status,
                            );

                            for (index, instruction) in
                                bytecode_program.instructions.iter().enumerate()
                            {
                                writeln!(bytecode_file, "{}: {:#?}", index, instruction).report(
                                    "Failed to write bytecode instruction",
                                    &mut report_status,
                                );
                            }

                            // ------------------------------------------------
                            // BYTECODE VALIDATION
                            // ------------------------------------------------

                            writeln!(bytecode_file, "\n========== BYTECODE VALIDATION ==========")
                                .report(
                                    "Failed to write bytecode validation heading",
                                    &mut report_status,
                                );

                            let bytecode_validation_errors =
                                BytecodeValidator::validate(bytecode_program);

                            for error in &bytecode_validation_errors {
                                writeln!(bytecode_file, "{}", error).report(
                                    "Failed to write bytecode validation error",
                                    &mut report_status,
                                );
                            }

                            if bytecode_validation_errors.is_empty() {
                                writeln!(
                                    bytecode_file,
                                    "\nBytecode validation completed successfully!"
                                )
                                .report(
                                    "Failed to write bytecode validation summary",
                                    &mut report_status,
                                );

                                println!("Bytecode validation completed successfully!");

                                // ------------------------------------------------
                                // VIRTUAL MACHINE EXECUTION
                                // ------------------------------------------------

                                writeln!(bytecode_file, "\n========== VM EXECUTION ==========")
                                    .report(
                                        "Failed to write VM execution heading",
                                        &mut report_status,
                                    );

                                let mut vm = VirtualMachine::new(bytecode_program);

                                match vm.run() {
                                    Ok(()) => {
                                        writeln!(
                                            bytecode_file,
                                            "VM execution completed successfully!"
                                        )
                                        .report(
                                            "Failed to write VM execution status",
                                            &mut report_status,
                                        );

                                        writeln!(bytecode_file, "\nProgram output:").report(
                                            "Failed to write VM output heading",
                                            &mut report_status,
                                        );

                                        println!("\n========== PROGRAM OUTPUT ==========");

                                        for line in vm.output() {
                                            writeln!(bytecode_file, "{}", line).report(
                                                "Failed to write program output",
                                                &mut report_status,
                                            );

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
                                        .report(
                                            "Failed to write VM runtime error",
                                            &mut report_status,
                                        );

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
                                .report(
                                    "Failed to write bytecode validation summary",
                                    &mut report_status,
                                );

                                println!(
                                    "Bytecode validation failed with {} error(s).",
                                    bytecode_validation_errors.len()
                                );
                            }
                        } else {
                            writeln!(
                                bytecode_file,
                                "\nBytecode generation returned no program despite reporting no errors."
                            ).report(
                                "Failed to write bytecode generation status",
                                &mut report_status
                            );

                            println!("Bytecode generation did not produce a program.");
                        }
                    } else {
                        exit_code = ExitCode::FAILURE;

                        writeln!(
                            ir_file,
                            "Optimized IR validation failed with {} error(s).",
                            optimized_validation_errors.len()
                        )
                        .report(
                            "Failed to write optimized validation summary",
                            &mut report_status,
                        );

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

    if report_status.has_errors() {
        exit_code = ExitCode::FAILURE;
        eprintln!(
            "Error: compiler report generation was incomplete. {}",
            report_status
                .first_error
                .as_deref()
                .unwrap_or("Unknown report I/O error")
        );
    } else {
        println!("\nCompiler reports generated successfully!");
        println!("Report directory: {}", report_dir.display());
    }

    exit_code
}

#[cfg(test)]
mod cli_tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<CliAction, String> {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        parse_cli_args(&args)
    }

    #[test]
    fn test_help_flag() {
        assert_eq!(parse(&["--help"]), Ok(CliAction::Help));
        assert_eq!(parse(&["-h"]), Ok(CliAction::Help));
    }

    #[test]
    fn test_version_flag() {
        assert_eq!(parse(&["--version"]), Ok(CliAction::Version));
        assert_eq!(parse(&["-V"]), Ok(CliAction::Version));
    }

    #[test]
    fn test_run_command() {
        assert_eq!(
            parse(&["run", "test.nxs"]),
            Ok(CliAction::Run("test.nxs".to_string()))
        );
    }

    #[test]
    fn test_short_file_command() {
        assert_eq!(
            parse(&["test.nxs"]),
            Ok(CliAction::Run("test.nxs".to_string()))
        );
    }

    #[test]
    fn test_missing_source_file() {
        assert!(parse(&[]).is_err());
        assert!(parse(&["run"]).is_err());
    }

    #[test]
    fn test_too_many_arguments() {
        assert!(parse(&["run", "test.nxs", "extra"]).is_err());
        assert!(parse(&["test.nxs", "extra"]).is_err());
    }

    #[test]
    fn test_unknown_option() {
        assert!(parse(&["--unknown"]).is_err());
    }
}
