use std::{collections::HashSet, sync::Arc};

use keystone_lang::{
    Direction, Error, Event, ExternalApi, eval_all, parse, validate_allowed_commands,
};

struct Api;

impl ExternalApi for Api {
    fn is_touched(&self) -> bool {
        false
    }

    fn is_empty(&self, _: Direction) -> bool {
        false
    }

    fn send_signal(&self, _: &str) {}

    fn receive_signal(&self, _: &str) -> bool {
        false
    }
}

fn prints(source: &str) -> Vec<String> {
    eval_all(source, Arc::new(Api))
        .unwrap()
        .into_iter()
        .filter_map(|event| match event {
            Event::Print(text) => Some(text),
            _ => None,
        })
        .collect()
}

fn outside(line: usize, character: char) -> Result<Vec<keystone_lang::Statement>, Error> {
    Err(Error::NonAsciiOutsideString { line, character })
}

#[test]
fn strings_can_hold_any_language() {
    assert_eq!(prints("print \"ねこ\""), ["ねこ"]);
    assert_eq!(prints("print \"你好\""), ["你好"]);
    assert_eq!(
        prints("word = \"ＡＢＣ　ねこ\"\nprint word"),
        ["ＡＢＣ　ねこ"]
    );
}

#[test]
fn names_must_be_ascii() {
    assert_eq!(parse("ねこ = 1"), outside(1, 'ね'));
    assert_eq!(parse("café = 1"), outside(1, 'é'));
    assert_eq!(parse("x = 1\nprint 猫"), outside(2, '猫'));
}

#[test]
fn full_width_characters_outside_strings_are_reported_with_their_line() {
    assert_eq!(parse("move　up"), outside(1, '\u{3000}'));
    assert_eq!(parse("print 1\n\nｍｏｖｅ up"), outside(3, 'ｍ'));
    assert_eq!(parse("print “a”"), outside(1, '“'));
    // After a string closes, the code is outside it again.
    assert_eq!(parse("print \"ねこ\"　"), outside(1, '\u{3000}'));
}

#[test]
fn lines_count_inside_the_whole_program() {
    let source = "loop 2\n    print \"いち\"\n    move　up\nend";

    assert_eq!(parse(source), outside(3, '\u{3000}'));
}

#[test]
fn every_entry_point_reports_it() {
    let expected = Error::NonAsciiOutsideString {
        line: 1,
        character: 'ね',
    };

    assert_eq!(eval_all("ねこ = 1", Arc::new(Api)), Err(expected.clone()));
    assert_eq!(
        validate_allowed_commands("ねこ = 1", &HashSet::new()),
        Err(expected)
    );
}

#[test]
fn ascii_names_still_work() {
    assert_eq!(prints("cat_2 = \"ねこ\"\nprint cat_2"), ["ねこ"]);
}
