use std::{panic, sync::Arc};

use keystone_lang::{Direction, Error, Event, ExternalApi, Side, eval, eval_all};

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

fn run(source: &str) -> Result<Vec<Event>, Error> {
    eval_all(source, Arc::new(Api))
}

#[test]
fn turn_takes_left_and_right() {
    assert_eq!(
        run("turn left\nturn right"),
        Ok(vec![Event::Turn(Side::Left), Event::Turn(Side::Right)])
    );
}

#[test]
fn other_directions_are_an_error_instead_of_a_panic() {
    for (source, direction) in [
        ("turn up", Direction::Up),
        ("turn down", Direction::Down),
        ("turn forward", Direction::Forward),
        ("turn back", Direction::Back),
        ("d = up\nturn d", Direction::Up),
    ] {
        let result = panic::catch_unwind(|| run(source));

        assert_eq!(
            result.expect("should not panic"),
            Err(Error::InvalidTurn { direction }),
            "{source:?}"
        );
    }
}

#[test]
fn the_error_comes_when_the_turn_runs() {
    let mut events = eval("turn left\nturn up\nturn right", Arc::new(Api)).unwrap();

    assert_eq!(events.next(), Some(Ok(Event::Turn(Side::Left))));
    assert_eq!(
        events.next(),
        Some(Err(Error::InvalidTurn {
            direction: Direction::Up
        }))
    );
}
