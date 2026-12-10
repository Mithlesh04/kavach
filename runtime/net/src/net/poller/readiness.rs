// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The readiness queue on Linux and macOS (decision 0046): epoll and
//! kqueue through `mio`. A socket is registered for reading and writing
//! under its number, and each event says which it is ready for.

use super::Seen;
use mio::{Events, Interest, Poll, Token};
use std::time::Duration;

pub use mio::event::Source;

/// The token of `Registry::interrupt`: sockets count from 1.
const INTERRUPT: Token = Token(0);

/// The waiting side of one worker's queue.
pub(super) struct Queue {
    poll: Poll,
    events: Events,
}

/// Registers sockets with one worker's queue, and ends its waits.
pub(super) struct Registry {
    registry: mio::Registry,
    interrupt: mio::Waker,
}

/// A new queue; `None` when the system gives none.
pub(super) fn make() -> Option<(Queue, Registry)> {
    let poll = Poll::new().ok()?;
    let registry = poll.registry().try_clone().ok()?;
    let interrupt = mio::Waker::new(poll.registry(), INTERRUPT).ok()?;
    let queue = Queue {
        poll,
        events: Events::with_capacity(256),
    };
    Some((
        queue,
        Registry {
            registry,
            interrupt,
        },
    ))
}

impl Queue {
    /// Waits up to `timeout` (`None`: as long as it takes) for events,
    /// and puts what they say in `seen`.
    pub(super) fn wait(
        &mut self,
        timeout: Option<Duration>,
        seen: &mut Vec<Seen>,
    ) -> std::io::Result<()> {
        seen.clear();
        self.poll.poll(&mut self.events, timeout)?;
        for e in self.events.iter() {
            let failed = e.is_error();
            seen.push(Seen {
                n: e.token().0,
                read: e.is_readable() || e.is_read_closed() || failed,
                write: e.is_writable() || e.is_write_closed() || failed,
                closed: e.is_read_closed() || failed,
            });
        }
        Ok(())
    }
}

const BOTH: Interest = Interest::READABLE.add(Interest::WRITABLE);

impl Registry {
    /// Registers `source` under number `n`.
    pub(super) fn register(&self, source: &mut impl Source, n: usize) -> bool {
        self.registry.register(source, Token(n), BOTH).is_ok()
    }

    /// Gives `source`, registered here already, the number `n`.
    pub(super) fn reregister(&self, source: &mut impl Source, n: usize) -> bool {
        self.registry.reregister(source, Token(n), BOTH).is_ok()
    }

    /// Takes `source` off the queue.
    pub(super) fn deregister(&self, source: &mut impl Source) -> bool {
        self.registry.deregister(source).is_ok()
    }

    /// Ends a wait on the queue now.
    pub(super) fn interrupt(&self) {
        let _ = self.interrupt.wake();
    }
}
