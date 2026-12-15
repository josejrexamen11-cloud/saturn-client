# SATURN Client

An original, lightweight Minecraft 26.3 client-side HUD project for Starling/Sunrise.

SATURN is Feather-inspired in feature scope, but uses its own implementation and visual design. It does not include Feather Client source code or assets.

## Current target

- Minecraft Java 26.3
- Starling 0.9.2 / Sunrise mod catalog
- Native Sunrise mod (`.smod` source package)

## Planned modules

FPS, CPS, keystrokes, coordinates, armor HUD, potion HUD, totem counter, toggle sprint, and a draggable/resizable HUD editor.

## Install

After the Sunrise project manifest has been generated and the workflow passes, use Starling's **Installed → Add from source → Repository** and enter this repository URL:

`https://github.com/josejrexamen11-cloud/saturn-client`

Native mods execute with the permissions shown by Starling's trust prompt. Review the source before accepting it.

## Build validation

GitHub Actions installs the official Sunrise mod tool, creates the pinned native project manifest for Minecraft 26.3, and runs `cargo sunrise-mod check`. The mod is not considered release-ready until that check passes and it is tested in Starling.

Not an official Minecraft product. Not associated with Mojang, Microsoft, Feather Client, Starling, or Sunrise.
