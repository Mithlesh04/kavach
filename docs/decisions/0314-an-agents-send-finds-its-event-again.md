# 0314. An agent's send finds its event again

- **Status:** Accepted (a maintainer, 2026-12-18)
- **Date:** 2026-12-18
- **Changes:** [0025](0025-agents-resume-by-replaying-a-journal.md), [0072](0072-approvals-that-wait-across-restarts.md), [0073](0073-durable-agents-across-restarts.md), [0312](0312-an-events-calls-have-numbers.md), spec [8.5](../spec/08-capabilities-and-agents/05-agent-modes.md)

## Context

A handler of one agent can send an event to another: `try clerk.refund(5)`. The receiver's journal has an event of its own for it. Until 1.0.1 the sender's journal had nothing about the send. So when the program stopped before the sender's handler ended, the handler ran again, sent again, and the receiver handled a second event: a payment made there was made twice. In tests, both engines did it.

## Decision

1. **A send is numbered like a call** (decision 0312): `Clerk.refund` with its arguments. A send made inside a capability's implementation gets a number made with that call's.
2. **The receiver's event has the send's key**, such as `Desk-3-2`, and a word made with the salt of the sender's event, so a journal that was deleted and begins at 1 again can't give the same key. Both, and where the sender's journal is, are written in the same line as the event, before the handler starts.
3. **The same send finds that event, and never starts another:**
   - The event ended: its handler runs again from the receiver's journal, as after a crash. Each call gives its recorded outcome, so nothing is done again, and the send gives the same value or the same error, whatever its type. When its journal doesn't say how a call ended, as one that a caught panic stopped, or its handler panics now, the sender's event stops.
   - It didn't end: it goes on from where it stopped. If it already goes on in this run, the send waits for it. When it waits for a person, `start` of the sending agent doesn't wait for it (decision 0072).
   - It was set aside: the sender's event stops with a message, as nobody knows how the send ended. A person looks at both.
   - It had another handler or other arguments: the sender's event stops, as with a call.

   A send of a durable agent never joins another event that only has equal arguments, and no other send joins its event (decision 0072).
4. **The sender's journal notes that a send ended**, and the text when the receiver's handler panicked: the send then fails with the same text after a restart, as the handler may have gone on after it. A send that ended, but whose event the receiver no longer knows, stops the sender's event.
5. **The receiver keeps an ended event while its sender may ask for it again.** When the receiver starts, it looks into the sender's journal: the event is dropped once the sender's event has ended, and no agent may ask for that one either. Nothing more is written. A sender's journal that can't be read keeps the event.

## Consequences

- A payment that a second agent makes has one event and one key, in any number of stops.
- An event of Kavach 1.0.1 or older has no notes of its sends. One that goes on and sends an event stops with a message, as the send may have been made before.
- Not covered, as there is nothing to find the event by:
  - A receiver with no journal (`journal: false`). A send that ended stops the sender's event after a restart, and one the stop cut off is sent again.
  - A receiver's journal that someone deleted: a send the stop cut off starts a new event. One that ended stops the sender's event.
  - A receiver in another program. There is no send between programs: the sender makes a capability call, such as an HTTP request, which runs at least once. Pass `agents.call_key()` with the request, and let the other program keep the keys it has seen.
- A send whose time limit passed isn't sent again. The receiver's event is unfinished and goes on at the next start, as any event that a stop cut off.

## Alternatives considered

- **Keep the send's outcome in the sender's journal,** as for a call. A handler can give any value and any error, and a `match` can ask which error it was (decision 0050). A journal holds JSON, so a recorded error would come back as text only, and the sender could choose another branch. The receiver's own journal gives the real value.
- **Make the receiver's calls part of the sender's event.** Then the receiver's journal, limits and approvals would be split over the journals of all its senders.
- **The sender tells the receiver to drop an event** when its own event ends. That is one more kind of line, and wrong in a chain: when a desk sends to a clerk and the clerk to a bank, the clerk's event may be asked for again after it ended, and then it needs the bank's.
- **Refuse a send from a durable handler.** Safe, but agents that hand work to each other are what Kavach is for.
