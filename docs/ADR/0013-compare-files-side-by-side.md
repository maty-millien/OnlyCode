# 0013: Compare files side by side

- Status: Accepted
- Date: 2026-12-22

## Context

Agents change files, and the user needs to review what they did. The look of the JetBrains diff was asked for: two columns, with colored blocks joined by curves.

## Decision

**What is compared.** The last commit, on the left, and the file on disk, on the right. This is what the colors of the sidebar already mean. Comparing with the index would show nothing for a file that is fully staged.

**Opening.** The list of changes opens the diff, and the list of files opens the plain file. See ADR 0014.

**Data.** `project` reads the committed file with `git cat-file --filters`, so that both sides have the line endings and filters of the checkout. Lines and words are compared with `similar`, which accepts a time limit: after 500 ms the result is less precise but still correct. Words are split by our own function, because `similar` only splits them at spaces.

**Scrolling.** No empty lines are added. One position, counted in rows, drives both columns: where one side has more lines, the other one waits. The lines a third of the way down the view are the ones kept side by side. The curves are drawn from the positions of both columns, in the same frame.

**Colors.** They are mixed from the colors of the theme. Changed lines are pale, and only the changed words, line numbers and curves are stronger, so that the code stays readable. Removed lines are gray, as in JetBrains.

**Motion.** Nothing is animated. The diff appears when it is ready, and moving between changes is immediate, because both happen many times a day.

**Refresh.** The status of a file does not change when a modified file is modified again. The open diff therefore checks the commit and the date and size of the file every two seconds, and keeps its place when it changes.

## Consequences

- Git filters run when a diff opens. With Git LFS this may download the committed file, in the background.
- Folding and long lines are described in ADR 0016, and reverting in ADR 0017.
