# 0014: Review changes locally

- Status: Accepted
- Date: 2026-12-23

## Context

The user reviews what agents change and needs to know what is still unread. The "Diff | File" switch in the header mixed two tasks in one place.

## Decision

**Two lists.** The sidebar shows either the files or the changes, as in VS Code. The list decides what a click opens: the plain file or its diff. The header keeps one icon that opens the other one.

**What a checkbox means.** "I have read this", as "Viewed" on GitHub. In JetBrains the same checkbox means "include into the commit". We did not copy that, because agents often stage files themselves, which would check changes that nobody read. Reviewing never touches Git.

**One checkbox per change.** The file has one too: it checks or clears all its changes, and shows a dash when only some are checked.

**Recognizing a change.** A change is known by its path and by a hash of its old and new lines, not by its position. A change that moves stays checked, and a change that is edited is unchecked. Equal changes in one file are told apart by their order. A file without lines to compare, such as an image, counts as one change, known by its date, size and commit.

**Which files.** Every file that differs from the last commit, with new and deleted files. New files that Git does not track yet keep their usual color in the list of files, as decided in ADR 0006.

**Keyboard.** Space checks the current change, which has a blue outline, and goes to the next unread one, then to the next file. When the current change is out of sight, Space only shows it, so that nothing is marked without being seen. F7 and Shift+F7 move between changes, and at the last one a second press opens the next file, Alt+Left and Alt+Right between files, and F4 opens the file. Nothing is animated.

## Consequences

- What was read is forgotten when the app closes or another folder opens.
- The changes of a file are computed again only when its date, its size or the last commit is different.
- The first reading compares every changed file, which takes longer in a repository with many new files.
- These keys work only while a diff is open. While the search field is open, Space and letters type text instead, while F4 and F7 still work.
