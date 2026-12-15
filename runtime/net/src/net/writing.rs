// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! One write at a time on a connection (spec 14.10). A write that waits
//! for room is tried again later, and another task may write meanwhile:
//! its bytes must not land inside the first one's, and on Windows the
//! first one's finished send must be counted by the write it was for. So
//! a write takes the connection's turn at its first try and keeps it
//! until it ends or is given up.

use super::{Shared, Try, poller};
use std::sync::atomic::{AtomicU8, Ordering};

/// Nobody writes.
const FREE: u8 = 0;
/// A write has the turn.
const TAKEN: u8 = 1;
/// A write has the turn, and another was told to wait for it.
const AWAITED: u8 = 2;

/// Whose turn it is to write on a connection.
#[derive(Default)]
pub(super) struct Turn(AtomicU8);

impl Turn {
    /// Takes the turn; `false` while another write has it, which wakes
    /// those waiting to write once it ends.
    fn take(&self) -> bool {
        let (to, order) = (&self.0, Ordering::AcqRel);
        loop {
            match to.compare_exchange(FREE, TAKEN, order, Ordering::Acquire) {
                Ok(_) => return true,
                Err(AWAITED) => return false,
                Err(_) => {
                    let noted = to.compare_exchange(TAKEN, AWAITED, order, Ordering::Acquire);
                    if noted != Err(FREE) {
                        return false;
                    }
                }
            }
        }
    }
}

/// One `conn.write(data)`, from its first try until it is done, has
/// failed, or is dropped (its task was cancelled, or it timed out).
pub struct Writing<'c> {
    conn: &'c Shared,
    sent: usize,
    has_turn: bool,
}

impl Shared {
    /// A write on this connection, not tried yet.
    pub fn writing(&self) -> Writing<'_> {
        Writing {
            conn: self,
            sent: 0,
            has_turn: false,
        }
    }
}

impl Writing<'_> {
    /// One try at sending the rest of `data`, the same at each try; done
    /// when all of it is sent.
    pub fn go_on(&mut self, data: &[u8]) -> Try<()> {
        if !self.has_turn {
            if !self.conn.turn.take() {
                return Try::Wait;
            }
            self.has_turn = true;
        }
        let tried = self.conn.write(data, &mut self.sent);
        if !matches!(tried, Try::Wait) {
            self.end();
        }
        tried
    }

    /// Gives the turn back, and wakes the tasks waiting for it.
    fn end(&mut self) {
        if !std::mem::take(&mut self.has_turn) {
            return;
        }
        if self.conn.turn.0.swap(FREE, Ordering::AcqRel) == AWAITED
            && let Some(n) = self.conn.token()
        {
            poller::write_ended(n);
        }
    }
}

impl Drop for Writing<'_> {
    fn drop(&mut self) {
        self.end();
    }
}
