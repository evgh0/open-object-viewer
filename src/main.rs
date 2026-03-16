mod math;

use env_logger::Env;
use imgui::{Condition, Context};
use imgui_wgpu::{Renderer, RendererConfig};
use imgui_winit_support::{HiDpiMode, WinitPlatform};
use log::error;
use pixels::{Pixels, SurfaceTexture};
use std::time::Instant;
use winit::dpi::LogicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::window::WindowBuilder;

fn main() {
    env_logger::Builder::from_env(Env::default().default_filter_or("info")).init();
    
    let event_loop = EventLoop::new();
    let window = {
        let size = LogicalSize::new(640.0, 480.0);
        WindowBuilder::new()
            .with_title("Hello Pixels + ImGui")
            .with_inner_size(size)
            .with_min_inner_size(size)
            .build(&event_loop)
            .expect("Failed to build window")
    };

    let mut pixels = {
        let window_size = window.inner_size();
        let surface_texture = SurfaceTexture::new(window_size.width, window_size.height, &window);
        Pixels::new(640, 480, surface_texture).expect("Failed to create pixels")
    };

    let mut imgui = Context::create();
    let mut platform = WinitPlatform::init(&mut imgui);
    platform.attach_window(imgui.io_mut(), &window, HiDpiMode::Default);

    imgui.set_ini_filename(None);

    let renderer_config = RendererConfig {
        texture_format: pixels.render_texture_format(),
        ..Default::default()
    };

    let mut renderer = Renderer::new(&mut imgui, pixels.device(), pixels.queue(), renderer_config);

    let mut last_frame = Instant::now();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Poll;

        platform.handle_event(imgui.io_mut(), &window, &event);

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(size),
                ..
            } => {
                if let Err(err) = pixels.resize_surface(size.width, size.height) {
                    error!("pixels.resize_surface() failed: {err}");
                    *control_flow = ControlFlow::Exit;
                }
                if let Err(err) = pixels.resize_buffer(size.width, size.height) {
                    error!("pixels.resize_buffer() failed: {err}");
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::WindowEvent {
                event: WindowEvent::ScaleFactorChanged { new_inner_size, .. },
                ..
            } => {
                if let Err(err) = pixels.resize_surface(new_inner_size.width, new_inner_size.height) {
                    error!("pixels.resize_surface() failed: {err}");
                    *control_flow = ControlFlow::Exit;
                }
                if let Err(err) = pixels.resize_buffer(new_inner_size.width, new_inner_size.height) {
                    error!("pixels.resize_buffer() failed: {err}");
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::MainEventsCleared => {
                window.request_redraw();
            }
            Event::RedrawRequested(_) => {
                let now = Instant::now();
                imgui.io_mut().update_delta_time(now - last_frame);
                last_frame = now;

                platform
                    .prepare_frame(imgui.io_mut(), &window)
                    .map_err(|e| error!("Prepare frame failed: {}", e))
                    .ok();
                        let ui = imgui.frame();

                        let [win_width, win_height] = ui.io().display_size;
                        let sidebar_width = 200.0;

                        // Left Sidebar
                        ui.window("Left Sidebar")
                            .position([0.0, 0.0], Condition::Always)
                            .size([sidebar_width, win_height], Condition::Always)
                            .resizable(false)
                            .movable(false)
                            .collapsible(false)
                            .build(|| {
                                ui.text("Left Panel");
                                ui.separator();
                                ui.text("Application Menu");
                                if ui.button("File") {
                                    println!("File clicked");
                                }
                            });

                        // Right Sidebar
                        ui.window("Right Sidebar")
                            .position([win_width - sidebar_width, 0.0], Condition::Always)
                            .size([sidebar_width, win_height], Condition::Always)
                            .resizable(false)
                            .movable(false)
                            .collapsible(false)
                            .build(|| {
                                ui.text("Right Panel");
                                ui.separator();
                                ui.text("Properties/Info");
                                let mouse_pos = ui.io().mouse_pos;
                                ui.text(format!(
                                    "Mouse: ({:.1}, {:.1})",
                                    mouse_pos[0], mouse_pos[1]
                                ));
                            });

                        platform.prepare_render(ui, &window);
                        let draw_data = imgui.render();

                // Clear the pixel buffer (black)
                let width = pixels.texture().size().width as usize;
                for (i, pixel) in pixels.frame_mut().chunks_exact_mut(4).enumerate() {
                    let x = (i % width) / 50;
                    let y = (i / width) / 50;
                    let is_white = (x + y) % 2 == 0;
                    
                    if is_white {
                        pixel.copy_from_slice(&[255, 255, 255, 255]);
                    } else {
                        pixel.copy_from_slice(&[0, 0, 0, 255]);
                    }
                }

                if let Err(err) = pixels.render_with(|encoder, render_target, context| {
                    context.scaling_renderer.render(encoder, render_target);
                    
                    let mut rpass = encoder.begin_render_pass(&pixels::wgpu::RenderPassDescriptor {
                        label: Some("imgui"),
                        color_attachments: &[Some(pixels::wgpu::RenderPassColorAttachment {
                            view: render_target,
                            resolve_target: None,
                            ops: pixels::wgpu::Operations {
                                load: pixels::wgpu::LoadOp::Load,
                                store: true,
                            },
                        })],
                        depth_stencil_attachment: None,
                    });

                    renderer
                        .render(draw_data, &context.queue, &context.device, &mut rpass)
                        .map_err(|e| e.to_string())?;

                    Ok(())
                }) {
                    error!("pixels.render_with() failed: {err}");
                    *control_flow = ControlFlow::Exit;
                }
            }
            _ => {}
        }
    });
}
