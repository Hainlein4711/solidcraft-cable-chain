# Cable Chain for SolidCraft

![Cable Chain overview](images/workshop-card.png)

Printable drag chains and cable-routing hardware for 3D printers, CNC routers, and laser cutters in clean-room Rust/WebAssembly: articulated open-top or closed drag-chain links, 2020/4040 end mounts, snap-in crossbar sets, parametric cable combs, and gantry strain reliefs.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open [Cable Chain on SolidCraft Workshop](https://workshop.solidcraft.io/plugin/hainlein/cable-chain) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-cable-chain
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

All five tools are in the **Cable Chain** drop-down.

| Tool | In the Cable Chain drop-down | Description |
|---|---|---|
| `chain-link` | **Articulated Drag-Chain Link** | Open-top or closed drag-chain link with configurable channel size, pitch, pivot clearance, and wall thickness. |
| `chain-end-mount` | **Drag-Chain End Mount** | 2020 (M5), 4040 (M8), or flat (M4) end mount with pivot bore and optional zip-tie strain-relief slots. |
| `chain-snap-bar` | **Snap-In Chain Crossbar Set** | 1–6 snap-in crossbars sized to match your open-top chain link width and clearance. |
| `cable-comb` | **Parametric Cable Comb** | 2–10 slot cable organizer comb with M4 screw ears, 2020 extrusion tab, or flat adhesive base. |
| `gantry-strain-relief` | **Gantry / Extruder Strain Relief** | Cantilever saddle arm with zip-tie channels for 2020, 4040, or flat M4 mounting. |

### How the links join

Every link has two inner walls with a hole at one end and two outer walls with a pin at the other. Spread the outer walls slightly and push the pins into the holes of the next link. The pins end inside the walls, so nothing crosses the cables. The chain bends towards the open side and stays straight the other way; the reply gives the largest angle per joint as `max_bend_deg`. An end mount has the same holes as a link and takes the pin end of the first one.

## In SolidCraft

![Cable Chain in SolidCraft](images/in-app.png)

## Previews

| Open-Top Chain Link (15x15) | Closed Chain Link (10x15) | 2020 End Mount |
|---|---|---|
| ![15x15 open-top drag chain link](images/chain-link-open.png) | ![10x15 closed drag chain link](images/chain-link-closed.png) | ![2020 drag chain end mount](images/chain-end-mount.png) |

| Snap-In Crossbars (4x) | 6-Slot Cable Comb | Gantry Strain Relief |
|---|---|---|
| ![4x snap-in chain crossbars](images/chain-snap-bar.png) | ![6-slot parametric cable comb](images/cable-comb.png) | ![2020 gantry strain relief](images/gantry-strain-relief.png) |

## Build & Test

```sh
./build.sh
```

## Works well with

- **[Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit)** — 2020–4040 extrusion frames, end caps, T-nuts, and corner brackets.
- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Printability checks and clearance fits for articulated links.
- **[Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)** — Fan guards and duct adapters for the same printer or CNC.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Brackets](https://workshop.solidcraft.io/plugin/hainlein/brackets), [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/cable-chain) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-cable-chain/issues). Every comment is read and answered.

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Cable Chain is free and open-source (`MIT OR Apache-2.0`).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
