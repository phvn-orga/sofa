# sofa

sofa turns a PC connected to a TV into a TV device of its own. Open the sofa app
on the TV: the PC wakes up and the TV shows the sofa hub, driven by the TV remote
or a game controller, without unlocking or touching the desktop session. Open the
PC app on the TV and the normal desktop is back. The hub runs streaming services
with TV-style navigation, and later native apps and games.

## Status

Design and spike stage. Nothing here is ready for daily use yet.

- [Design](docs/design.md): goals, architecture, decisions, limits and the prototype plan.
- [Research](docs/research/): navigation, isolation, sessions, controllers, the TV link and prior art, with sources.

## Running the current spike

The spike is a Tauri app (Windows) that shows a few tiles and opens each service
in a kiosk browser; F9 returns to the tiles.

```sh
ni
nr tauri dev
```

## Licence

[MIT](LICENSE)
