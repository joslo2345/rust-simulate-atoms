# Rust Simulate Atoms

A 3D simulation of hydrogen-like electron orbitals written in Rust using [macroquad](https://macroquad.rs/).

The simulation visualizes the probability density of different electron orbitals ($s$, $p$, and $d$ orbitals) using an acceptance-rejection sampling method to generate point clouds. The points are colored based on their probability density, providing an intuitive and beautiful 3D representation of atomic orbitals.

## Features

- **3D Visualization**: Renders electron orbitals in a 3D space with a grid.
- **Multiple Orbitals**: Supports visualizing $1s$, $2s$, $2p$, $3s$, $3p$, and $3d$ orbitals.
- **Two Control Schemes**: Includes two separate binaries for different rotation controls (Keyboard Arrows and Mouse Drag).
- **Real-time Rendering**: Built with `macroquad` for fast, real-time rendering.

## Requirements

Ensure you have [Rust](https://www.rust-lang.org/tools/install) installed on your system.

## Running the Simulations

The repository contains two different binary targets. Run them using Cargo:

### 1. Arrow Keys Control

Rotate the camera using the `Up`, `Down`, `Left`, `Right` arrow keys.

```bash
cargo run --bin arrows-simulation
```

### 2. Mouse Control

Rotate the camera by clicking and dragging with the `Left Mouse Button`.

```bash
cargo run --bin mouse-simulation
```

## Controls

Once the simulation is running, it will constantly update and you can interact with it using the following keys:

- **Key `1`**: $1s$ orbital ($n=1, l=0, m=0$)
- **Key `2`**: $2s$ orbital ($n=2, l=0, m=0$)
- **Key `3`**: $2p_z$ orbital ($n=2, l=1, m=0$)
- **Key `4`**: $3s$ orbital ($n=3, l=0, m=0$)
- **Key `5`**: $3p_z$ orbital ($n=3, l=1, m=0$)
- **Key `6`**: $3d_{z^2}$ orbital ($n=3, l=2, m=0$)

## How It Works

The simulation uses simplified real parts of spherical harmonics for the angular component and simplified hydrogenic radial functions for the radial component. 

Points are generated randomly in a 3D space (`r`, `theta`, `phi`) and an acceptance-rejection method is used to keep points based on the calculated probability density `$|\psi(r, \theta, \phi)|^2$` of the selected orbital. For the points kept, they are drawn as spheres colored brightly proportional to their probability density. This effectively samples the continuous probability density function, creating a dense point cloud where the electron is most likely to be found.
