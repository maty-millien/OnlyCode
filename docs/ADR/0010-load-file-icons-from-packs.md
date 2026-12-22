# 0010: Load file icons from packs

- Status: Accepted
- Date: 2026-12-22

## Context

Every file had the same icon. Each file type, and folders with a special role such as `.git`, should have their own, and changing the whole set should be easy, even while the app is running.

## Decision

All icons live in `assets/icons/`, outside the crates:

| Folder | Content |
|---|---|
| `interface/` | Icons of the app itself: chevrons, folders, buttons. |
| `files/<pack>/` | One icon pack for files and folders. |

A pack is a folder with a `pack.json` and an `svg/` folder. `pack.json` contains:

- `default`: the icon of a file that no rule matches.
- `default_folder`: the same for a folder, optional. Without it, the folder keeps the interface icon.
- `full_color`: whether the SVG files keep their own colors. Otherwise each icon has a single color.
- `colors`: names for colors, optional.
- `files` and `folders`: rules, each with an icon, an optional color, and the `names`, `prefixes` and `suffixes` it applies to. A suffix starts with `.`, `-` or `_`. A folder rule can also name the icon of the `open` folder. A key such as `.github/ci.yml` or `spec/.js` only applies inside that parent folder.

The full name wins, then the longest prefix, then the longest suffix. Case is ignored.

A new crate, `icons`, reads the packs and finds the icon of a file or folder name. It does not depend on GPUI or on another crate of ours. `ui` keeps the active pack and draws its icons. The View > File Icons menu lists every pack and switches at once.

To add a pack, add its folder. To change the default one, change `DEFAULT_PACK` in `crates/ui/src/file_icon.rs`.

### The atom-material pack

This is the default pack. It is a copy of the [Atom Material Icons](https://github.com/mallowigi/a-file-icon-vscode) extension for VS Code, version 2.0.1, under the MIT license. We kept its dark theme mappings and the SVG files they use, without their license comment. `LICENSE.md` in the pack has the notices and lists the changes.

VS Code also picks icons by language. For the languages of its built-in extensions, we turned them into names and suffixes, used only when the extension has no other rule. When a rule for a parent folder and a longer suffix both match, VS Code takes the most precise one, or the icon it registered last when they are equal. We computed the result of these cases, so `pack.json` lists them as keys such as `mocks/.service.ts`.

A few icons that the extension names but does not contain use the default icon, or the closed folder.

### The file-icons pack

It comes from [file-icons/atom](https://github.com/file-icons/atom). That project has icon fonts and regular expressions instead of SVG files and a list of names. We converted both once, so the app needs neither its fonts nor a regular expression engine. Its folder rules only cover special folders, so we added our own, with its icons, for `.cargo`, `crates`, `src`, `docs`, `scripts`, `assets`, `images` and `tests`. They are at the end of `folders` in `pack.json`.

`LICENSES.md` in the pack gives the origin of each font.

## Consequences

- Packs are part of the release binary, which grows by about 6 MB.
- In the file-icons pack, rules that look at the whole path, the content or a pattern that cannot be listed were left out. Those files get a more general icon.
- GPUI draws an SVG file in one color. Icons in full color are drawn as images, decoded in the background the first time they appear.
- GPUI only draws the menu on macOS, so the pack cannot be changed on the other systems yet.
- The chosen pack is not saved: the app starts with the default one.
- In the file-icons pack, a folder with its own icon looks the same open or closed, and only the chevron changes.
