# Open Object Viewer

![Teapot Render](demo/screenshots/teepot.png)

Open Object Viewer is a modular **CPU Rasterizer** written in Rust. It is designed specifically for **educational purposes**, providing a transparent implementation of a modern GPU-style rendering pipeline entirely in software.

## Philosophy

The goal of this project is to demystify the graphics pipeline. Unlike modern graphics APIs (Vulkan, DirectX, Metal) which abstract away the inner workings of the GPU, Open Object Viewer implements every stage—from vertex transformation to fragment shading—on the CPU. This allows students and enthusiasts to inspect, debug, and understand the mathematics and algorithms that power real-time 3D rendering.

## Key Features

- **Pseudo-Shader Architecture**: Implements a modular pipeline with explicit `vertex` and `fragment` stages that mimic GLSL/HLSL shaders.
- **Full 3D Clipping**: Sutherland-Hodgman clipping against all 6 frustum planes (Left, Right, Top, Bottom, Near, Far) performed in clip space.
- **Barycentric Rasterization**: A robust triangle filling algorithm using barycentric coordinates.
- **Perspective-Correct Interpolation**: High-fidelity attribute interpolation (UVs, Normals, Positions) across triangle surfaces, accounting for perspective projection.
- **Depth Testing**: A standard Z-buffer implementation for correct occlusion.
- **Interactive UI**: Integrated `dear imgui` for real-time camera and scene manipulation.
- **Cross-Platform**: Built on top of `pixels` and `winit` for seamless operation across Linux, macOS, and Windows.

## The Rendering Pipeline

The project codebase is organized to trace the life of a triangle:

1.  **Vertex Stage** (`src/pipeline/vertex.rs`): Transforms local vertex data into clip space using View and Projection matrices.
2.  **Clipping** (`src/pipeline/clipping.rs`): Discards or clips geometry outside the view frustum.
3.  **Rasterization** (`src/pipeline/rasterizer.rs`): Converts clipped triangles into fragments (pixels), calculating screen-space coverage and perspective-correct weights.
4.  **Fragment Stage** (`src/pipeline/fragment.rs`): Calculates the final color of each pixel (e.g., lighting, texturing).

## Controls

- **Orbit**: `Middle Mouse Button`
- **Pan**: `Shift + Middle Mouse Button`
- **Zoom**: `Mouse Wheel`
- **UI**: Use the ImGui panels to adjust rendering parameters and view statistics.

## Prerequisites

- [Rust](https://rustup.rs/) (latest stable)
- A graphics driver supporting WGPU (used only for final frame buffer display via `pixels`).

## Running the Project

To start the viewer, simply run:

```bash
cargo run --release
```

*Note: It is highly recommended to run with `--release` for optimal CPU rasterization performance.*

## Troubleshooting

The project uses the following versions to ensure compatibility:

- `pixels` 0.13
- `winit` 0.27
- `imgui` 0.10
- `imgui-winit-support` 0.10
