// Compiled into the disposable workflow checkout only.
struct DesktopProbe {
    inner: app::App,
    step: usize,
}

impl eframe::App for DesktopProbe {
    fn raw_input_hook(&mut self, ctx: &egui::Context, input: &mut egui::RawInput) {
        self.inner.raw_input_hook(ctx, input);
        if self.step == 0 {
            return;
        }
        let ctrl = matches!(self.step, 1 | 2 | 9 | 10);
        let modifiers = egui::Modifiers {
            ctrl,
            ..Default::default()
        };
        input.events.push(egui::Event::ModifiersChanged(modifiers));
        let key = match self.step {
            1 | 2 | 9 | 10 => Some(egui::Key::K),
            5 | 6 | 13 | 14 => Some(egui::Key::Escape),
            _ => None,
        };
        if let Some(key) = key {
            input.events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed: self.step % 2 == 1,
                repeat: false,
                modifiers,
            });
        }
        if self.step == 3 || self.step == 11 {
            input.events.push(egui::Event::Text("paletteprobe".into()));
        }
        self.step += 1;
    }

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.inner.logic(ctx, frame);
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.inner.ui(ui, frame);
        let ctx = ui.ctx();
        match self.step {
            0 => {
                if let Some(index) = &self.inner.index {
                    assert!(index.files.iter().any(|file| file.path == "example.py"));
                    println!("PROBE indexed example.py");
                    self.step = 1;
                }
            }
            5 | 13 => {
                assert!(self.inner.show_command_palette);
                assert_eq!(self.inner.palette_query, "paletteprobe");
                println!("PROBE palette text accepted at step {}", self.step);
            }
            7 => {
                assert!(!self.inner.show_command_palette);
                assert!(self.inner.palette_query.is_empty());
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(760., 480.)));
            }
            15.. => {
                assert!(!self.inner.show_command_palette);
                assert!(self.inner.palette_query.is_empty());
                let size = ctx.viewport_rect().size();
                if size.x <= 765. && size.y <= 485. {
                    println!("PROBE narrow window {} x {}", size.x, size.y);
                    println!("PROBE complete");
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
            _ => {}
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
}
