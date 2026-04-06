use imgui::{Condition, Ui};
use crate::scene_old::Shading;

pub struct Gui {
    //
    pub alpha: f32,
    pub beta: f32,
    pub gamma: f32,
}

impl Gui {
    pub fn new() -> Self {
        Self { alpha: 0.0, beta: 0.0, gamma: 0.0 }
    }

    pub fn draw_old(&mut self, ui: &Ui, scene: &mut crate::scene_old::Scene, camera: &mut crate::camera::Camera) {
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

                ui.text("Camera");
                ui.text("Position");
                ui.slider("Camera X##campos", -50.0, 50.0, &mut camera.position.x);
                ui.slider("Camera Y##campos", -50.0, 50.0, &mut camera.position.y);
                ui.slider("Camera Z##campos", -50.0, 50.0, &mut camera.position.z);



                ui.separator();

                for (i, mesh) in scene.meshes.iter_mut().enumerate() {
                    ui.tree_node_config(format!("Mesh {}", i)).opened(false, Condition::FirstUseEver).build(|| {
                        ui.text("Position");
                        ui.slider(format!("X##pos{}", i), -10.0, 10.0, &mut mesh.position.x);
                        ui.slider(format!("Y##pos{}", i), -10.0, 10.0, &mut mesh.position.y);
                        ui.slider(format!("Z##pos{}", i), -10.0, 10.0, &mut mesh.position.z);

                        ui.text("Rotation");
                        ui.slider(format!("Pitch##rot{}", i), 0.0, std::f32::consts::TAU, &mut mesh.rotation.x);
                        ui.slider(format!("Yaw##rot{}", i), 0.0, std::f32::consts::TAU, &mut mesh.rotation.y);
                        ui.slider(format!("Roll##rot{}", i), 0.0, std::f32::consts::TAU, &mut mesh.rotation.z);

                        ui.text("Scale");
                        ui.slider(format!("X##scale{}", i), 0.1, 10.0, &mut mesh.scale.x);
                        ui.slider(format!("Y##scale{}", i), 0.1, 10.0, &mut mesh.scale.y);
                        ui.slider(format!("Z##scale{}", i), 0.1, 10.0, &mut mesh.scale.z);
                    });
                }

                ui.separator();
                ui.text("Sun (Light Source)");
                ui.text("Position");
                ui.slider("Sun X##sunpos", -20.0, 20.0, &mut scene.sun.position.x);
                ui.slider("Sun Y##sunpos", -20.0, 20.0, &mut scene.sun.position.y);
                ui.slider("Sun Z##sunpos", -20.0, 20.0, &mut scene.sun.position.z);

                ui.text("Color");
                ui.slider("Red##suncolor", 0.0, 1.0, &mut scene.sun.color.x);
                ui.slider("Green##suncolor", 0.0, 1.0, &mut scene.sun.color.y);
                ui.slider("Blue##suncolor", 0.0, 1.0, &mut scene.sun.color.z);

                ui.separator();
                ui.text("Settings");
                ui.text("Shading Mode");
                let shading_modes = ["Flat", "Rounded"];
                let mut current_shading = match &scene.settings.shading {
                    Shading::Flat => 0,
                    Shading::Rounded => 1,
                };
                if ui.combo("##shadingmode", &mut current_shading, &shading_modes, |mode| {
                    std::borrow::Cow::Borrowed(mode)
                }) {
                    scene.settings.shading = match current_shading {
                        0 => Shading::Flat,
                        1 => Shading::Rounded,
                        _ => Shading::Flat,
                    };
                }

                ui.separator();
                ui.text("Global Rotation (Legacy)");
                ui.slider("Rotation: Alpha", 0.0, std::f32::consts::TAU, &mut self.alpha);
                ui.slider("Rotation: Beta", 0.0, std::f32::consts::TAU, &mut self.beta);
                ui.slider("Rotation: Gamma", 0.0, std::f32::consts::TAU, &mut self.gamma);


                let mouse_pos = ui.io().mouse_pos;
                ui.text(format!(
                    "Mouse: ({:.1}, {:.1})",
                    mouse_pos[0], mouse_pos[1]
                ));
            });
    }

    pub fn draw(&mut self, ui: &Ui, camera: &mut crate::camera::Camera) {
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

                ui.text("Camera");
                ui.text("Position");
                ui.slider("Camera X##campos", -50.0, 50.0, &mut camera.position.x);
                ui.slider("Camera Y##campos", -50.0, 50.0, &mut camera.position.y);
                ui.slider("Camera Z##campos", -50.0, 50.0, &mut camera.position.z);



                ui.separator();


                ui.text("Global Rotation (Legacy)");
                ui.slider("Rotation: Alpha", 0.0, std::f32::consts::TAU, &mut self.alpha);
                ui.slider("Rotation: Beta", 0.0, std::f32::consts::TAU, &mut self.beta);
                ui.slider("Rotation: Gamma", 0.0, std::f32::consts::TAU, &mut self.gamma);



                let mouse_pos = ui.io().mouse_pos;
                ui.text(format!(
                    "Mouse: ({:.1}, {:.1})",
                    mouse_pos[0], mouse_pos[1]
                ));
            });
    }
}
