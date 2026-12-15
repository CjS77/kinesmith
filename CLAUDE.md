# Kinesmith

Kinesmith turns a chronicle (recorded facts and assets) into a video using a storyboard (directions, layout and timing instructions).

Use the Kanban board to plan, track and review your implementation phase.

## Kanban tickets

* Every ticket is a *small, self-contained* piece of work. 
* The complete set of changes for a PR (excluding docs and tests) should be < 400 LoC. Never > 1000. Once a PR's code change set exceeds 
  500, start to see if it should be split into multiple PRs and tickets.
* Group several related tickets together to form an Epic.

### Build folders

* Build a ticket's worktree with `CARGO_TARGET_DIR=/home/code/projects/kinesmith/.worktrees/<ticket>`, e.g.
  `.worktrees/k-312`. Give each ticket its own folder, and put build folders nowhere else.
* Delete the ticket's folder as part of landing it, or when it is discarded. Landing isn't finished until the folder is gone.

## Stick to the spec

Build what the ticket and the design ask for, and nothing more. This holds when refining, implementing and reviewing.

- **Don't over-engineer.** No abstractions, options, configuration or extension points the spec doesn't call for.
- **Don't look for monsters under the bed.** Don't add handling, retries, validation or defensive layers for problems the
  spec doesn't name and nothing shows can happen. Safety checks the design names *are* the spec: build those in full.
- **Note sharp edges; leave them be.** If you spot a real risk or limit outside the spec, don't fix it in this PR. Record it
  on the ticket with `kanban_note`, starting `Sharp edge:`, saying what could go wrong and when, so it can be considered later.
- **Critical bugs are the exception.** Fix a critical bug or vulnerability in the PR; a reviewer would ask for it anyway.

## Reviews

When reviewing a ticket, re-read the mission-statement and the design docs and ask yourself:
- Is this ticket clearly and unambiguously moving us towards the mission?
- Is the change completely in line with the architecture design?

### Removing excess code
The only bug-free code is that which was never written. Is there any code in the PR that we should *remove*?
Is this change over-engineered? Is there code that _seems_ useful but was not actually asked for, and is not part of the design?

If the extra code fixes a critical bug or vulnerability, keep it: a reviewer would ask for the fix anyway.

If it only makes the system safer, or is useful in some other way:
- Remove it anyway. It wasn't in the scope of the PR
- Create a new ticket, arguing for the inclusion of the code in a follow-up PR.


## Epics

Each feature is an Epic. The epic describes what a feature does, and why. The epic ties the threads of the tickets together. Because 
tickets are so small, sometime context can be lost. The Epic's description fills  that gap.

## Domain-driven design

We take the philosophy of Evans's *Domain-Driven Design*, not its rituals: code that says
what the business means, parts with one clear job, rules that are hard to break by accident.

- **Ubiquitous language.** `design/glossary.md` names things, in docs and code alike: one
  name per concept, defined once. A new concept enters the glossary before the code.
  ZeroClaw's terms come first; flag any clash.
- **Bounded contexts.** Each component (input screen, action check, items, store) has its
  own model and crate; don't reach into another's internals.
- **Context maps.** Conform to ZeroClaw; put a translation layer in front of outside
  systems (Gmail, WhatsApp, customer records, Venice); use small versioned contracts
  between separately released parts.
- **Core domain first.** Effort goes where Naomi is distinctive; plumbing stays plain.
- **Tactical patterns only where they earn their place:** value objects as newtypes valid
  on construction, entities by id, aggregates as consistency boundaries,
  domain events in the past tense. Keep domain logic pure, with I/O at the edges, and name
  functions for what they mean, not how they work.
