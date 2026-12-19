use crate::lexer::scanner::Scanner;
use crate::lexer::token::{Literal, TokenKind};
use crate::parser::Parser;
use crate::parser::ast::{BinaryOp, ExprKind, StmtKind, Type, UnaryOp};
use crate::parser::error::ParseError;

fn parse_source(source: &str) -> (crate::parser::ast::Program, Vec<ParseError>) {
    let mut scanner = Scanner::new(source);
    let scan_result = scanner.scan_tokens();

    assert!(
        scan_result.errors.is_empty(),
        "Unexpected lexical errors: {:#?}",
        scan_result.errors
    );

    let mut parser = Parser::new(scan_result.tokens);
    let program = parser.parse_program();

    (program, parser.errors().to_vec())
}

fn parse_valid(source: &str) -> crate::parser::ast::Program {
    let (program, errors) = parse_source(source);

    assert!(errors.is_empty(), "Unexpected parser errors: {:#?}", errors);

    program
}

fn assert_assignment_desugars_to(
    source: &str,
    expected_operator: BinaryOp,
    expected_value: Literal,
) {
    let program = parse_valid(source);

    assert_eq!(program.statements.len(), 2);

    let StmtKind::Assignment { name, value } = &program.statements[1].kind else {
        panic!("Expected an assignment statement.");
    };

    assert_eq!(name, "x");

    let ExprKind::Binary {
        left,
        operator,
        right,
    } = &value.kind
    else {
        panic!("Expected a binary expression as the assignment value.");
    };

    assert!(matches!(
        &left.kind,
        ExprKind::Identifier(name) if name == "x"
    ));

    assert_eq!(*operator, expected_operator);

    assert!(matches!(
        &right.kind,
        ExprKind::Literal(value) if value == &expected_value
    ));
}

fn assert_has_errors(source: &str) -> (crate::parser::ast::Program, Vec<ParseError>) {
    let (program, errors) = parse_source(source);

    assert!(
        !errors.is_empty(),
        "Expected parsing errors, but none were reported."
    );

    (program, errors)
}

#[test]
fn test_empty_program() {
    let program = parse_valid("");

    assert!(program.statements.is_empty());
}

#[test]
fn test_single_integer_declaration() {
    let program = parse_valid("let age: int = 20;");

    assert_eq!(program.statements.len(), 1);

    assert!(matches!(
        &program.statements[0].kind,
        StmtKind::VariableDeclaration {
            name,
            var_type: Type::Int,
            ..
        } if name == "age"
    ));
}

#[test]
fn test_all_supported_variable_types() {
    let program = parse_valid(
        r#"
        let age: int = 20;
        let height: float = 1.75;
        let active: bool = true;
        let name: string = "NEXUS";
        "#,
    );

    assert_eq!(program.statements.len(), 4);

    assert!(matches!(
        &program.statements[0].kind,
        StmtKind::VariableDeclaration {
            var_type: Type::Int,
            ..
        }
    ));

    assert!(matches!(
        &program.statements[1].kind,
        StmtKind::VariableDeclaration {
            var_type: Type::Float,
            ..
        }
    ));

    assert!(matches!(
        &program.statements[2].kind,
        StmtKind::VariableDeclaration {
            var_type: Type::Bool,
            ..
        }
    ));

    assert!(matches!(
        &program.statements[3].kind,
        StmtKind::VariableDeclaration {
            var_type: Type::String,
            ..
        }
    ));
}

#[test]
fn test_multiple_variable_declarations() {
    let program = parse_valid(
        r#"
        let a: int = 10;
        let b: int = 20;
        let c: int = 30;
        "#,
    );

    assert_eq!(program.statements.len(), 3);
}

#[test]
fn test_declaration_with_complex_initializer() {
    let program = parse_valid("let result: int = (10 + 5) * 2;");

    assert_eq!(program.statements.len(), 1);
}

#[test]
fn test_declaration_with_boolean_expression() {
    let program = parse_valid("let result: bool = 10 > 5 && true;");

    assert_eq!(program.statements.len(), 1);
}

#[test]
fn test_print_string_literal() {
    let program = parse_valid(r#"print("Hello NEXUS");"#);

    assert_eq!(program.statements.len(), 1);

    assert!(matches!(
        &program.statements[0].kind,
        StmtKind::Print { .. }
    ));
}

#[test]
fn test_print_identifier() {
    let program = parse_valid("let age: int = 20; print(age);");

    assert_eq!(program.statements.len(), 2);
}

#[test]
fn test_print_expression() {
    let program = parse_valid("print(10 + 20 * 3);");

    assert_eq!(program.statements.len(), 1);
}

#[test]
fn test_simple_assignment() {
    let program = parse_valid("let age: int = 20; age = 25;");

    assert_eq!(program.statements.len(), 2);

    assert!(matches!(
        &program.statements[1].kind,
        StmtKind::Assignment { name, .. } if name == "age"
    ));
}

#[test]
fn test_assignment_with_expression() {
    let program = parse_valid("let age: int = 20; age = age + 5;");

    assert_eq!(program.statements.len(), 2);
}

#[test]
fn test_multiple_assignments() {
    let program = parse_valid(
        r#"
        let x: int = 0;
        x = 10;
        x = x + 5;
        x = x * 2;
        "#,
    );

    assert_eq!(program.statements.len(), 4);
}

#[test]
fn test_empty_block() {
    let program = parse_valid("{}");

    assert_eq!(program.statements.len(), 1);

    match &program.statements[0].kind {
        StmtKind::Block { statements } => {
            assert!(statements.is_empty());
        }
        _ => panic!("Expected a block statement."),
    }
}

#[test]
fn test_block_with_multiple_statements() {
    let program = parse_valid(
        r#"
        {
            let x: int = 10;
            print(x);
            x = 20;
        }
        "#,
    );

    match &program.statements[0].kind {
        StmtKind::Block { statements } => {
            assert_eq!(statements.len(), 3);
        }
        _ => panic!("Expected a block statement."),
    }
}

#[test]
fn test_nested_blocks() {
    let program = parse_valid(
        r#"
        {
            print("Outer");
            {
                print("Inner");
            }
        }
        "#,
    );

    match &program.statements[0].kind {
        StmtKind::Block { statements } => {
            assert_eq!(statements.len(), 2);

            assert!(matches!(&statements[1].kind, StmtKind::Block { .. }));
        }
        _ => panic!("Expected an outer block."),
    }
}

#[test]
fn test_if_without_else() {
    let program = parse_valid(
        r#"
        if (true) {
            print("True");
        }
        "#,
    );

    match &program.statements[0].kind {
        StmtKind::If { else_branch, .. } => {
            assert!(else_branch.is_none());
        }
        _ => panic!("Expected an if statement."),
    }
}

#[test]
fn test_if_with_else() {
    let program = parse_valid(
        r#"
        if (true) {
            print("True");
        } else {
            print("False");
        }
        "#,
    );

    match &program.statements[0].kind {
        StmtKind::If { else_branch, .. } => {
            assert!(else_branch.is_some());
        }
        _ => panic!("Expected an if statement."),
    }
}

#[test]
fn test_nested_if_else() {
    let program = parse_valid(
        r#"
        if (true) {
            if (false) {
                print("Inner true");
            } else {
                print("Inner false");
            }
        } else {
            print("Outer false");
        }
        "#,
    );

    match &program.statements[0].kind {
        StmtKind::If { then_branch, .. } => {
            assert!(matches!(
                &then_branch.kind,
                StmtKind::Block { statements }
                    if matches!(&statements[0].kind, StmtKind::If { .. })
            ));
        }
        _ => panic!("Expected an if statement."),
    }
}

#[test]
fn test_basic_while_loop() {
    let program = parse_valid(
        r#"
        while (true) {
            print("Running");
        }
        "#,
    );

    assert!(matches!(
        &program.statements[0].kind,
        StmtKind::While { .. }
    ));
}

#[test]
fn test_nested_while_loops() {
    let program = parse_valid(
        r#"
        while (true) {
            while (false) {
                print("Inner");
            }
        }
        "#,
    );

    match &program.statements[0].kind {
        StmtKind::While { body, .. } => {
            assert!(matches!(
                &body.kind,
                StmtKind::Block { statements }
                    if matches!(&statements[0].kind, StmtKind::While { .. })
            ));
        }
        _ => panic!("Expected an outer while statement."),
    }
}

#[test]
fn test_multiplication_has_higher_precedence_than_addition() {
    let program = parse_valid("print(10 + 2 * 3);");

    let StmtKind::Print { expression } = &program.statements[0].kind else {
        panic!("Expected print statement.");
    };

    match &expression.kind {
        ExprKind::Binary {
            operator: BinaryOp::Add,
            right,
            ..
        } => {
            assert!(matches!(
                &right.kind,
                ExprKind::Binary {
                    operator: BinaryOp::Multiply,
                    ..
                }
            ));
        }
        _ => panic!("Expected addition at the root."),
    }
}

#[test]
fn test_parentheses_override_precedence() {
    let program = parse_valid("print((10 + 2) * 3);");

    let StmtKind::Print { expression } = &program.statements[0].kind else {
        panic!("Expected print statement.");
    };

    assert!(matches!(
        &expression.kind,
        ExprKind::Binary {
            operator: BinaryOp::Multiply,
            left,
            ..
        } if matches!(&left.kind, ExprKind::Grouping(_))
    ));
}

#[test]
fn test_subtraction_is_left_associative() {
    let program = parse_valid("print(10 - 3 - 2);");

    let StmtKind::Print { expression } = &program.statements[0].kind else {
        panic!("Expected print statement.");
    };

    match &expression.kind {
        ExprKind::Binary {
            operator: BinaryOp::Subtract,
            left,
            ..
        } => {
            assert!(matches!(
                &left.kind,
                ExprKind::Binary {
                    operator: BinaryOp::Subtract,
                    ..
                }
            ));
        }
        _ => panic!("Expected subtraction at the root."),
    }
}

#[test]
fn test_unary_operators() {
    let program = parse_valid("print(!-10);");

    let StmtKind::Print { expression } = &program.statements[0].kind else {
        panic!("Expected print statement.");
    };

    match &expression.kind {
        ExprKind::Unary {
            operator: UnaryOp::Not,
            operand,
        } => {
            assert!(matches!(
                &operand.kind,
                ExprKind::Unary {
                    operator: UnaryOp::Negate,
                    ..
                }
            ));
        }
        _ => panic!("Expected logical NOT at the root."),
    }
}

#[test]
fn test_all_arithmetic_operators() {
    let program = parse_valid("print(10 + 5 - 2 * 3 / 2 % 2);");

    assert_eq!(program.statements.len(), 1);
}

#[test]
fn test_all_comparison_operators() {
    let program = parse_valid(
        r#"
        print(1 < 2);
        print(1 > 2);
        print(1 <= 2);
        print(1 >= 2);
        "#,
    );

    assert_eq!(program.statements.len(), 4);
}

#[test]
fn test_all_equality_operators() {
    let program = parse_valid(
        r#"
        print(1 == 2);
        print(1 != 2);
        "#,
    );

    assert_eq!(program.statements.len(), 2);
}

#[test]
fn test_logical_and_or_precedence() {
    let program = parse_valid("print(true || false && true);");

    let StmtKind::Print { expression } = &program.statements[0].kind else {
        panic!("Expected print statement.");
    };

    match &expression.kind {
        ExprKind::Binary {
            operator: BinaryOp::Or,
            right,
            ..
        } => {
            assert!(matches!(
                &right.kind,
                ExprKind::Binary {
                    operator: BinaryOp::And,
                    ..
                }
            ));
        }
        _ => panic!("Expected logical OR at the root."),
    }
}

#[test]
fn test_complex_expression() {
    let program = parse_valid("print(!(10 + 5 * 2 >= 20) || true && false);");

    assert_eq!(program.statements.len(), 1);
}

#[test]
fn test_literal_types_are_preserved() {
    let program = parse_valid(
        r#"
        print(123);
        print(1.5);
        print(true);
        print("hello");
        "#,
    );

    let expected = [
        Literal::Integer(123),
        Literal::Float(1.5),
        Literal::Boolean(true),
        Literal::String("hello".to_string()),
    ];

    for (statement, expected_literal) in program.statements.iter().zip(expected.iter()) {
        let StmtKind::Print { expression } = &statement.kind else {
            panic!("Expected print statement.");
        };

        assert!(matches!(
            &expression.kind,
            ExprKind::Literal(value) if value == expected_literal
        ));
    }
}

#[test]
fn test_missing_variable_name() {
    let (_, errors) = assert_has_errors("let : int = 20;");

    assert!(!errors.is_empty());
}

#[test]
fn test_missing_type_annotation() {
    let (_, errors) = assert_has_errors("let age = 20;");

    assert!(!errors.is_empty());
}

#[test]
fn test_invalid_variable_type() {
    let (_, errors) = assert_has_errors("let age: number = 20;");

    assert!(!errors.is_empty());
}

#[test]
fn test_missing_initializer() {
    let (_, errors) = assert_has_errors("let age: int = ;");

    assert!(!errors.is_empty());
}

#[test]
fn test_missing_declaration_semicolon() {
    let (_, errors) = assert_has_errors("let age: int = 20");

    assert!(!errors.is_empty());
}

#[test]
fn test_missing_assignment_operator() {
    let (_, errors) = assert_has_errors("let age: int = 20; age 25;");

    assert!(!errors.is_empty());
}

#[test]
fn test_missing_assignment_expression() {
    let (_, errors) = assert_has_errors("let age: int = 20; age = ;");

    assert!(!errors.is_empty());
}

#[test]
fn test_missing_assignment_semicolon() {
    let (_, errors) = assert_has_errors("let age: int = 20; age = 25");

    assert!(!errors.is_empty());
}

#[test]
fn test_print_missing_opening_parenthesis() {
    let (_, errors) = assert_has_errors(r#"print "Hello";"#);

    assert!(!errors.is_empty());
}

#[test]
fn test_print_missing_expression() {
    let (_, errors) = assert_has_errors("print();");

    assert!(!errors.is_empty());
}

#[test]
fn test_print_missing_closing_parenthesis() {
    let (_, errors) = assert_has_errors(r#"print("Hello";"#);

    assert!(!errors.is_empty());
}

#[test]
fn test_print_missing_semicolon() {
    let (_, errors) = assert_has_errors(r#"print("Hello")"#);

    assert!(!errors.is_empty());
}

#[test]
fn test_unexpected_closing_brace() {
    let (_, errors) = assert_has_errors("}");

    assert!(!errors.is_empty());
}

#[test]
fn test_missing_block_closing_brace() {
    let (_, errors) = assert_has_errors(
        r#"
        {
            print("Hello");
        "#,
    );

    assert!(!errors.is_empty());
}

#[test]
fn test_if_missing_opening_parenthesis() {
    let (_, errors) = assert_has_errors(
        r#"
        if true {
            print("Hello");
        }
        "#,
    );

    assert!(!errors.is_empty());
}

#[test]
fn test_if_missing_condition() {
    let (_, errors) = assert_has_errors(
        r#"
        if () {
            print("Hello");
        }
        "#,
    );

    assert!(!errors.is_empty());
}

#[test]
fn test_if_missing_closing_parenthesis() {
    let (_, errors) = assert_has_errors(
        r#"
        if (true {
            print("Hello");
        }
        "#,
    );

    assert!(!errors.is_empty());
}

#[test]
fn test_if_missing_body() {
    let (_, errors) = assert_has_errors(r#"if (true) print("Hello");"#);

    assert!(!errors.is_empty());
}

#[test]
fn test_while_missing_parentheses() {
    let (_, errors) = assert_has_errors(
        r#"
        while true {
            print("Hello");
        }
        "#,
    );

    assert!(!errors.is_empty());
}

#[test]
fn test_while_missing_condition() {
    let (_, errors) = assert_has_errors(
        r#"
        while () {
            print("Hello");
        }
        "#,
    );

    assert!(!errors.is_empty());
}

#[test]
fn test_while_missing_body() {
    let (_, errors) = assert_has_errors("while (true) print(1);");

    assert!(!errors.is_empty());
}

#[test]
fn test_recover_after_invalid_variable_declaration() {
    let (program, errors) = assert_has_errors(
        r#"
        let broken: int = ;
        print("Recovered");
        "#,
    );

    assert!(!errors.is_empty());

    assert_eq!(program.statements.len(), 1);

    assert!(matches!(
        &program.statements[0].kind,
        StmtKind::Print { .. }
    ));
}

#[test]
fn test_recover_after_invalid_assignment() {
    let (program, errors) = assert_has_errors(
        r#"
        let age: int = 20;
        age = ;
        print("Recovered");
        "#,
    );

    assert!(!errors.is_empty());

    assert_eq!(program.statements.len(), 2);

    assert!(matches!(
        &program.statements[1].kind,
        StmtKind::Print { .. }
    ));
}

#[test]
fn test_recover_after_missing_assignment_operator() {
    let (program, errors) = assert_has_errors(
        r#"
        let age: int = 20;
        age 25;
        print("Recovered");
        "#,
    );

    assert!(!errors.is_empty());

    assert_eq!(program.statements.len(), 2);

    assert!(matches!(
        &program.statements[1].kind,
        StmtKind::Print { .. }
    ));
}

#[test]
fn test_recover_after_missing_semicolon() {
    let (program, errors) = assert_has_errors(
        r#"
        let age: int = 20;
        age = 25
        print("Recovered");
        "#,
    );

    assert!(!errors.is_empty());

    assert!(
        program
            .statements
            .iter()
            .any(|statement| { matches!(&statement.kind, StmtKind::Print { .. }) })
    );
}

#[test]
fn test_recover_inside_block() {
    let (program, errors) = assert_has_errors(
        r#"
        {
            let broken: int = ;
            print("Recovered inside");
        }

        print("Recovered outside");
        "#,
    );

    assert!(!errors.is_empty());

    assert_eq!(program.statements.len(), 2);

    match &program.statements[0].kind {
        StmtKind::Block { statements } => {
            assert_eq!(statements.len(), 1);

            assert!(matches!(&statements[0].kind, StmtKind::Print { .. }));
        }
        _ => panic!("Expected a block."),
    }

    assert!(matches!(
        &program.statements[1].kind,
        StmtKind::Print { .. }
    ));
}

#[test]
fn test_recover_after_invalid_if_statement() {
    let (program, errors) = assert_has_errors(
        r#"
        if true {
            print("Invalid if");
        }

        print("Recovered");
        "#,
    );

    assert!(!errors.is_empty());

    assert!(
        program
            .statements
            .iter()
            .any(|statement| { matches!(&statement.kind, StmtKind::Print { .. }) })
    );
}

#[test]
fn test_recover_after_invalid_while_statement() {
    let (program, errors) = assert_has_errors(
        r#"
        while true {
            print("Invalid while");
        }

        print("Recovered");
        "#,
    );

    assert!(!errors.is_empty());

    assert!(
        program
            .statements
            .iter()
            .any(|statement| { matches!(&statement.kind, StmtKind::Print { .. }) })
    );
}

#[test]
fn test_parser_collects_multiple_errors() {
    let (program, errors) = assert_has_errors(
        r#"
        let first: int = ;
        let second: int = ;
        print("Still working");
        "#,
    );

    assert_eq!(errors.len(), 2);

    assert!(
        program
            .statements
            .iter()
            .any(|statement| { matches!(&statement.kind, StmtKind::Print { .. }) })
    );
}

#[test]
fn test_recover_after_unexpected_closing_brace() {
    let (program, errors) = assert_has_errors(
        r#"
        }
        print("Recovered");
        "#,
    );

    assert!(!errors.is_empty());

    assert_eq!(program.statements.len(), 1);

    assert!(matches!(
        &program.statements[0].kind,
        StmtKind::Print { .. }
    ));
}

#[test]
fn test_error_contains_expected_token() {
    let (_, errors) = assert_has_errors("let age: int = 20; age 25;");

    assert!(
        errors[0].expected.contains(&TokenKind::Assign),
        "Expected error to mention the assignment operator."
    );
}

#[test]
fn test_error_has_correct_line_number() {
    let (_, errors) = assert_has_errors("let age: int = 20;\nprint();");

    assert_eq!(errors[0].line, 2);
}

#[test]
fn test_parser_reaches_end_after_errors() {
    let (program, errors) = assert_has_errors(
        r#"
        let a: int = ;
        let b: int = ;
        print("End of program");
        "#,
    );

    assert_eq!(errors.len(), 2);

    assert_eq!(program.statements.len(), 1);
}

#[test]
fn test_compound_assignment() {
    assert_assignment_desugars_to(
        "let x: int = 10; x += 5;",
        BinaryOp::Add,
        Literal::Integer(5),
    );
}

#[test]
fn test_increment() {
    assert_assignment_desugars_to("let x: int = 10; x++;", BinaryOp::Add, Literal::Integer(1));
}

#[test]
fn test_decrement() {
    assert_assignment_desugars_to(
        "let x: int = 10; x--;",
        BinaryOp::Subtract,
        Literal::Integer(1),
    );
}

#[test]
fn test_prefix_increment() {
    assert_assignment_desugars_to("let x: int = 10; ++x;", BinaryOp::Add, Literal::Integer(1));
}

#[test]
fn test_prefix_decrement() {
    assert_assignment_desugars_to(
        "let x: int = 10; --x;",
        BinaryOp::Subtract,
        Literal::Integer(1),
    );
}

#[test]
fn test_prefix_increment_requires_identifier() {
    let (_, errors) = assert_has_errors("++10;");
    assert!(!errors.is_empty());
}

#[test]
fn test_expression_statement_not_supported() {
    let (_, errors) = assert_has_errors("10 + 20;");

    assert!(!errors.is_empty());
}
