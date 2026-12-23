# 0015: Check what is painted

- Status: Accepted
- Date: 2026-12-23

## Context

Line numbers, curves and turned icons are painted directly. They have no element to look up in a test, so mutation tests could break them without any test failing. GPUI only gives tests the painted rectangles.

## Decision

`painting.rs`, compiled only for tests, gives GPUI a renderer that records the scene instead of drawing it. Tests then read the rectangles, paths and sprites of a frame. No production code is needed for this.

GPUI's test fonts have empty glyphs, which are never painted. Ours have a fixed size, so each character can be counted and located, but not recognized.

GPUI's `bench-support` feature also exposes the scene. It was not chosen, because it adds dependencies and changes how GPUI is compiled.

## Consequences

- `image` is a development dependency, because the renderer trait names one of its types. GPUI already uses it, so nothing more is compiled.
- These tests cannot use `debug_bounds`, because GPUI only offers it in its other test context.
- A GPUI update can change the renderer and font traits.
