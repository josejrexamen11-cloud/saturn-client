# SATURN Client

SATURN is an original Minecraft 26.3 native client-side mod project for Starling/Sunrise. It uses its own code and visual design; it does not contain Feather Client source code or assets.

## Target

- Minecraft 26.3
- Sunrise native mod API 0.2
- Client-side native package (.smod)

## Current implementation

The current source registers a small SATURN HUD layer above the hotbar. It respects the game's hidden-HUD mode (F1).

The following requested Feather-style features are **not implemented yet**: FPS, CPS, ping, keystrokes, coordinates, armor and potion HUDs, totem counter, toggle sprint, a Right-Shift HUD editor, dragging, and resizing. They are not advertised as working until each is implemented against verified APIs and tested in-game.

## Build validation

GitHub Actions checks formatting, compiles the Rust crate against the API generated from the exact Sunrise commit pinned in sunrise-mod.toml, and runs Rust tests. A passing source check is not a substitute for testing the native mod in Starling.

To build a native package on a machine with the matching Sunrise mod tool installed, run:

```sh
cargo sunrise-mod check
cargo sunrise-mod build
```

The package is written to target/sunrise-mod/saturn_client.smod.

## Install from source

In the launcher, use the Installed tab's Add from source flow and provide:

https://github.com/josejrexamen11-cloud/saturn-client

The launcher will compile the native mod for the exact pinned Sunrise build. Native mods run with the player's permissions and are not sandboxed. Review the source and accept the launcher's native-code trust prompt only if you trust it.

Not an official Minecraft product. Not associated with Mojang, Microsoft, Feather Client, Starling, or Sunrise.
