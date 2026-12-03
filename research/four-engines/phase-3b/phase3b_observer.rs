use std::{cell::Cell, time::Duration};

#[derive(Clone, Copy)]
pub struct Observation {
    pub publisher: u64,
    pub construction: Duration,
    pub execution: Duration,
}

thread_local! {
    static LAST: Cell<Option<Observation>> = const { Cell::new(None) };
}

pub(crate) fn record(publisher: u64, construction: Duration, execution: Duration) {
    assert!(LAST
        .replace(Some(Observation {
            publisher,
            construction,
            execution,
        }))
        .is_none());
}

pub fn take() -> Observation {
    LAST.take()
        .expect("missing canonical execution observation")
}
