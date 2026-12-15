# SATURN Client

SATURN is an original Minecraft 26.3 native client-side mod project for Starling/Sunrise. It uses its own implementation and visual design; it does not contain Feather Client source code or assets.

## Target

- Minecraft 26.3
- Sunrise native mod API generated from the exact source revision pinned in sunrise-mod.toml
- Client-side native mod

## Implemented now

- SATURN-branded HUD layer above the hotbar.
- Respects Minecraft's hidden-HUD mode (F1).

## Not implemented yet

FPS, CPS, ping, keystrokes, coordinates, armor HUD, potion HUD, totem counter, toggle sprint, Right-Shift editor, dragging and resizing. These must not be treated as working features until implemented against the actual API and tested in Starling.

## Validation

GitHub Actions generates the mod API from the pinned Sunrise source, checks Rust formatting, compiles the crate and runs unit tests. This is source validation only; it does not produce a release-ready .smod package or prove in-game behavior. The pinned revision currently has no published SDK release asset, so the workflow deliberately avoids pretending it can run the official package builder.

## Installation status

This repository is source code, not a finished installable package yet. Do not import it as a completed client mod until a native package has been built and tested.

Native mods execute with the player's permissions and are not sandboxed. Review the source before trusting native code.

Not an official Minecraft product. Not associated with Mojang, Microsoft, Feather Client, Starling, or Sunrise.
