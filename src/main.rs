mod scene_old;
mod rasterizer;
mod ui;
mod oovm;
pub(crate) mod mesh_old;
pub(crate) mod camera;
mod clipper;
mod material;
mod texture;
mod pipeline;
mod scene;

use env_logger::Env;
use imgui::{Condition, Context};
use imgui_wgpu::{Renderer, RendererConfig};
use imgui_winit_support::{HiDpiMode, WinitPlatform};
use log::error;
use pixels::{Pixels, SurfaceTexture};
use std::time::Instant;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, Event, ModifiersState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::window::WindowBuilder;
use crate::camera::Camera;
use crate::mesh_old::Mesh;
use crate::scene_old::{LightSource, Scene};
use crate::ui::Gui;
use crate::oovm::Vec3;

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


    let mut scene = scene::Scene::new(
        vec![
            scene::mesh::Mesh::floor(),
            // scene::mesh::Mesh::cube(),
            scene::mesh::Mesh::icosphere(1),
        ],
        LightSource::default(),
    );

    let mut rasterizer = pipeline::rasterizer::Rasterizer::new(&pixels);

    let mut c = Camera::default();
    let mut gui = Gui::new();
    let mut r = rasterizer::Rasterizer::new(&pixels);

    let mut last_mouse_pos: Option<(f32, f32)> = None;
    let mut mouse_pos: (f32, f32) = (0.0, 0.0);
    let mut mouse_pressed_left = false;
    let mut mouse_pressed_middle = false;
    let mut mouse_pressed_right = false;
    let mut modifiers = ModifiersState::default();

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Poll;

        // Skip event handling if ImGui wants to capture input
        if imgui.io().want_capture_mouse || imgui.io().want_capture_keyboard {
            // platform.handle_event will still pass events for UI interaction
        }

        platform.handle_event(imgui.io_mut(), &window, &event);

        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::ModifiersChanged(new_modifiers),
                ..
            } => {
                modifiers = new_modifiers;
            }
            Event::WindowEvent {
                event: WindowEvent::CursorMoved { position, .. },
                ..
            } => {
                mouse_pos = (position.x as f32, position.y as f32);

                if let Some((last_x, last_y)) = last_mouse_pos {
                    let dx = mouse_pos.0 - last_x;
                    let dy = mouse_pos.1 - last_y;

                    if !imgui.io().want_capture_mouse {
                        if mouse_pressed_middle {
                            if modifiers.shift() {
                                // Pan
                                c.pan(dx, dy);
                            } else {
                                // Orbit
                                c.orbit(dx, dy, Vec3::new(0.0, 0.0, 0.0));
                            }
                        }
                    }
                }
                last_mouse_pos = Some(mouse_pos);
            }
            Event::WindowEvent {
                event: WindowEvent::MouseInput { state, button, .. },
                ..
            } => {
                let pressed = state == ElementState::Pressed;
                match button {
                    MouseButton::Left => mouse_pressed_left = pressed,
                    MouseButton::Middle => mouse_pressed_middle = pressed,
                    MouseButton::Right => mouse_pressed_right = pressed,
                    _ => {}
                }
            }
            Event::WindowEvent {
                event: WindowEvent::MouseWheel { delta, .. },
                ..
            } => {
                if !imgui.io().want_capture_mouse {
                    let zoom_amount = match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(pos) => (pos.y / 100.0) as f32,
                    };
                    c.zoom(zoom_amount);
                }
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

                c.aspect = size.width as f32 / size.height as f32;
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
                platform.prepare_frame(imgui.io_mut(), &window).expect("Failed to prepare frame");
                let ui = imgui.frame();

                // gui.draw(&ui, &mut scene, &mut c);
                gui.draw(&ui, &mut c);

                platform.prepare_render(&ui, &window);
                let draw_data = imgui.render();


                /*
                r.prepare(&pixels);
                scene.clear(&mut pixels);
                scene.render(&mut pixels, &c, &mut r);
                 */

                pipeline::run(&mut pixels, &mut rasterizer, &scene, &c);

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
