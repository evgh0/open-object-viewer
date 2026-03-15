# Open Object Viewer (Pixels + ImGui)

This project is a setup of `pixels` with `dear imgui` integration using `winit`.

## Prerequisites

- [Rust](https://rustup.rs/)
- A graphics driver supporting WGPU (Vulkan, Metal, or DX12).

## Running the Project

To run the project, use:

```powershell
cargo run
```

## Troubleshooting

If you encounter issues with `winit` versions, ensure that `pixels`, `imgui`, and `imgui-winit-support` are all using compatible versions of `winit` and `raw-window-handle`. The current configuration uses:

- `pixels` 0.13
- `winit` 0.27
- `imgui` 0.10
- `imgui-winit-support` 0.10
