use crate::{Dir, Nextable};

/// The type of the nexter.
#[derive(Debug)]
pub(super) enum Strategy {
    /// The first sibling directory.
    First(First),
    /// The last sibling directory.
    Last(Last),
    /// The previous sibling directory (step parameter specifies how many to go back).
    Previous(Previous),
    /// The next sibling directory (step parameter specifies how many to go forward).
    Next(Next),
    /// A random sibling directory (step parameter is ignored).
    Random(Random),
    /// Keep the current directory (step parameter is ignored).
    Keep(Keep),
}

impl Strategy {
    /// Dispatch to the strategy this value holds.
    pub(super) fn next_with<'a>(&self, dirs: &'a impl Nextable, step: i32) -> Option<Dir<'a>> {
        match self {
            Strategy::First(strategy) => strategy.next_with(dirs, step),
            Strategy::Last(strategy) => strategy.next_with(dirs, step),
            Strategy::Previous(strategy) => strategy.next_with(dirs, step),
            Strategy::Next(strategy) => strategy.next_with(dirs, step),
            Strategy::Random(strategy) => strategy.next_with(dirs, step),
            Strategy::Keep(strategy) => strategy.next_with(dirs, step),
        }
    }
}

/// The trait for nexter.
/// This trait defines the interface for obtaining the next directory.
pub(super) trait Nexter {
    /// Find the next directory with the given step.
    /// If the nexter type is `first`, `last`, `keep`, or `random`, the step parameter is ignored.
    fn next_with<'a>(&self, dirs: &'a impl Nextable, step: i32) -> Option<Dir<'a>>;
}

#[derive(Debug)]
pub(super) struct First {}
#[derive(Debug)]
pub(super) struct Last {}
#[derive(Debug)]
pub(super) struct Previous {}
#[derive(Debug)]
pub(super) struct Next {}
#[derive(Debug)]
pub(super) struct Random {}
#[derive(Debug)]
pub(super) struct Keep {}

impl Nexter for First {
    fn next_with<'a>(&self, dirs: &'a impl Nextable, _step: i32) -> Option<Dir<'a>> {
        if dirs.dirs().is_empty() {
            None
        } else {
            Some(Dir::new(dirs.dirs(), 0))
        }
    }
}

impl Nexter for Last {
    fn next_with<'a>(&self, dirs: &'a impl Nextable, _step: i32) -> Option<Dir<'a>> {
        if dirs.dirs().is_empty() {
            None
        } else {
            let next = dirs.dirs().len() - 1;
            Some(Dir::new(dirs.dirs(), next))
        }
    }
}

impl Nexter for Previous {
    fn next_with<'a>(&self, dirs: &'a impl Nextable, step: i32) -> Option<Dir<'a>> {
        next_impl(dirs, -i64::from(step))
    }
}

impl Nexter for Next {
    fn next_with<'a>(&self, dirs: &'a impl Nextable, step: i32) -> Option<Dir<'a>> {
        next_impl(dirs, i64::from(step))
    }
}

impl Nexter for Random {
    fn next_with<'a>(&self, dirs: &'a impl Nextable, _step: i32) -> Option<Dir<'a>> {
        if dirs.dirs().is_empty() {
            log::warn!("Random::next_with: no directory to choose");
            return None;
        }
        let next = rand::random_range(0..dirs.dirs().len());
        log::trace!("Random::next_with -> index {next}");
        Some(Dir::new(dirs.dirs(), next))
    }
}

impl Nexter for Keep {
    fn next_with<'a>(&self, dirs: &'a impl Nextable, _step: i32) -> Option<Dir<'a>> {
        match dirs.current_index() {
            Some(index) => Some(Dir::new(dirs.dirs(), index)),
            None => {
                log::warn!("Keep::next_with: no current directory to keep");
                None
            }
        }
    }
}

/// Find the directory of the `step` distance from the current one.
///
/// The unknown current directory ([`Nextable::current_index`] is [`None`]) is
/// treated as the position before the first directory. Therefore, the next
/// directory of it is the first one, and it has no previous directory.
///
/// The `step` is an [`i64`] so that no [`i32`] step given by the user overflows,
/// neither by negating it nor by adding it to the current index.
fn next_impl<'a>(dirs: &'a impl Nextable, step: i64) -> Option<Dir<'a>> {
    let current = dirs
        .current_index()
        .map_or(-1, |index| i64::try_from(index).unwrap());
    let next = current + step;
    let length = i64::try_from(dirs.dirs().len()).unwrap();
    log::trace!("next_impl(step={step}, current={current}, next={next})");
    if next < 0 || next >= length {
        log::warn!("next_impl: out of range (next={next}, len={length})",);
        None
    } else {
        Some(Dir::new(dirs.dirs(), usize::try_from(next).unwrap()))
    }
}
