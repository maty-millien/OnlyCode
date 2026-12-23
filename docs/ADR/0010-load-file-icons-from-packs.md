# 0010: Load file icons from packs

- Status: Accepted
- Date: 2026-12-22

## Context

Each file type, and folders with a special role, should have their own icon. Changing the whole set should be easy, even while the app is running.

## Decision

An icon pack is a folder in `assets/icons/files/`, with its SVG files and a `pack.json` that matches file and folder names to icons. Adding a pack needs no code.

The `icons` crate reads the packs and finds the icon of a name. `ui` draws it.

The `onlycode` pack is our own. The others come from other projects, which use regular expressions or the languages of VS Code. We converted their rules once into plain names, prefixes and suffixes, so that the app needs neither. The license files in each pack give its origin and our changes.

## Consequences

- Packs are part of the binary, which grows by about 13 MB.
- Rules that depend on the content of a file, or on a pattern that cannot be listed, were left out. Those files get a more general icon.
- Updating a pack from its source means converting it again.
