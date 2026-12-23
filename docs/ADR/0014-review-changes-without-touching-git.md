# 0014: Review changes without touching git

- Status: Accepted
- Date: 2026-12-23

## Context

The user reviews what agents change, and needs to know what is still unread and to refuse some changes. Agents may edit or stage the same files at the same moment.

## Decision

**A checkbox means "I have read this".** In JetBrains it means "include in the commit". We did not copy that, because agents often stage files themselves, which would check changes that nobody read.

**A change is known by its content.** It is identified by its path and a hash of its old and new lines, not by its position. A change that moves stays checked, and a change that is edited is unchecked.

**Reverting only writes the file on disk.** The file is read again first, and nothing is written if it is not what the diff shows. No dialog asks for confirmation, because the revert can be undone.

## Consequences

- Reviewing never changes the index or the history of git.
- What was read, and the reverts that can be undone, are forgotten when the app closes or another folder opens.
- An agent that writes between our check and our write can still lose its edit. The time between both is very short.
