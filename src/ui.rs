use std::f32::consts::PI;
use imgui::{Condition, Ui};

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

    pub fn draw(&mut self, ui: &Ui) {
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

