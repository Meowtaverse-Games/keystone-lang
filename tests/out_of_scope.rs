use keystone_lang::{Block, Error, OutOfScopeReason, Type, parse, validate_allowed_commands};
use std::collections::HashSet;

fn error(source: &str) -> Error {
    let commands = ["move", "print"].map(String::from).into();
    assert!(parse(source).is_ok(), "{source:?} should parse");
    validate_allowed_commands(source, &commands).expect_err("should be rejected")
}

fn out_of_scope(name: &str, reason: OutOfScopeReason) -> Error {
    Error::OutOfScope {
        name: name.to_string(),
        reason,
    }
}

#[test]
fn a_variable_never_set_is_a_name_error() {
    assert_eq!(
        error("print x"),
        Error::NameError {
            name: "x".to_string()
        }
    );
}

#[test]
fn a_variable_set_in_a_body_names_the_body() {
    for (source, block) in [
        ("loop 3\n    x = 1\nend\nprint x", Block::Loop),
        ("while false\n    x = 1\nend\nprint x", Block::While),
        ("if true\n    x = 1\nend\nprint x", Block::If),
    ] {
        assert_eq!(
            error(source),
            out_of_scope("x", OutOfScopeReason::SetInside(block)),
            "{source:?}"
        );
    }
}

#[test]
fn the_innermost_body_is_named() {
    let source = "loop 2\n    if true\n        x = 1\n    end\nend\nprint x";

    assert_eq!(
        error(source),
        out_of_scope("x", OutOfScopeReason::SetInside(Block::If))
    );
}

#[test]
fn a_variable_set_in_only_some_branches() {
    for source in [
        "if true\n    x = 1\nelse\n    print 1\nend\nprint x",
        "if true\n    print 1\nelse\n    x = 1\nend\nprint x",
        "if true\n    x = 1\nelse if true\n    x = 2\nend\nprint x",
    ] {
        assert_eq!(
            error(source),
            out_of_scope("x", OutOfScopeReason::SetInSomeBranches),
            "{source:?}"
        );
    }
}

#[test]
fn a_variable_set_with_different_types_in_the_branches() {
    let source = "if true\n    x = 1\nelse\n    x = \"cat\"\nend\nprint x";

    assert_eq!(
        error(source),
        out_of_scope(
            "x",
            OutOfScopeReason::DifferentTypes {
                then_type: Type::Uint,
                else_type: Type::String,
            }
        )
    );
}

#[test]
fn setting_the_variable_again_after_the_body_makes_it_usable() {
    let commands: HashSet<String> = ["print"].map(String::from).into();
    for source in [
        "loop 3\n    x = 1\nend\nx = 2\nprint x",
        "if true\n    x = 1\nelse\n    x = 2\nend\nprint x",
        "x = 0\nloop 3\n    x = x + 1\nend\nprint x",
    ] {
        assert_eq!(
            validate_allowed_commands(source, &commands),
            Ok(()),
            "{source:?}"
        );
    }
}

#[test]
fn changing_the_type_is_still_type_changed() {
    assert_eq!(
        error("x = 1\nx = \"cat\""),
        Error::TypeChanged {
            name: "x".to_string(),
            from: Type::Uint,
            to: Type::String,
        }
    );
}

#[test]
fn different_types_through_else_if_are_still_different_types() {
    let different = |then_type, else_type| {
        out_of_scope(
            "x",
            OutOfScopeReason::DifferentTypes {
                then_type,
                else_type,
            },
        )
    };

    assert_eq!(
        error("if true\n    x = 1\nelse if true\n    x = \"a\"\nelse\n    x = 2\nend\nprint x"),
        different(Type::Uint, Type::String)
    );
    assert_eq!(
        error("if true\n    x = 1\nelse if true\n    x = 2\nelse\n    x = \"a\"\nend\nprint x"),
        different(Type::Uint, Type::String)
    );
    assert_eq!(
        error("if true\n    x = \"a\"\nelse if true\n    x = 1\nelse\n    x = 2\nend\nprint x"),
        different(Type::String, Type::Uint)
    );
}

#[test]
fn else_if_without_a_last_else_is_still_set_in_some_branches() {
    assert_eq!(
        error("if true\n    x = 1\nelse if true\n    x = \"a\"\nend\nprint x"),
        out_of_scope("x", OutOfScopeReason::SetInSomeBranches)
    );
}

#[test]
fn the_same_type_through_else_if_is_usable() {
    let commands: HashSet<String> = ["print"].map(String::from).into();
    let source = "if true\n    x = 1\nelse if true\n    x = 2\nelse\n    x = 3\nend\nprint x";

    assert_eq!(validate_allowed_commands(source, &commands), Ok(()));
}

#[test]
fn a_reason_from_an_earlier_if_is_not_mixed_into_the_next_if() {
    let source = "if true\n    x = 1\nelse\n    x = \"a\"\nend\nif true\n    x = 2\nelse\n    print 1\nend\nprint x";

    assert_eq!(
        error(source),
        out_of_scope("x", OutOfScopeReason::SetInSomeBranches)
    );
}

#[test]
fn an_else_if_with_the_same_reason_as_an_earlier_if_is_still_its_own() {
    let source = "if true\n    x = 1\nelse\n    x = \"a\"\nend\nif true\n    x = 2\nelse if true\n    x = 3\nelse\n    x = \"b\"\nend\nprint x";

    assert_eq!(
        error(source),
        out_of_scope(
            "x",
            OutOfScopeReason::DifferentTypes {
                then_type: Type::Uint,
                else_type: Type::String,
            }
        )
    );
}

#[test]
fn a_variable_hidden_earlier_is_still_explained_inside_a_later_body() {
    let source = "loop 2\n    x = 1\nend\nif true\n    print x\nend";

    assert_eq!(
        error(source),
        out_of_scope("x", OutOfScopeReason::SetInside(Block::Loop))
    );
}
