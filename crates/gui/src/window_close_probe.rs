use super::*;

fn request_close(h: &mut Harness<'_, App>) -> bool {
    let root = egui::ViewportId::ROOT;
    h.input_mut()
        .viewports
        .get_mut(&root)
        .unwrap()
        .events
        .push(egui::ViewportEvent::Close);
    h.step();
    h.input_mut()
        .viewports
        .get_mut(&root)
        .unwrap()
        .events
        .clear();
    h.output().viewport_output[&root]
        .commands
        .contains(&egui::ViewportCommand::CancelClose)
}

#[test]
fn clean_window_closes_without_a_prompt() {
    let mut h = harness();
    assert!(!request_close(&mut h));
    assert!(h.query_by_label("Discard edits and quit").is_none());
}

#[test]
fn dirty_window_requires_a_deliberate_quit() {
    let mut h = harness();
    for path in ["one.rs", "two.rs"] {
        let app = h.state_mut();
        app.open_in_tabs(path.to_owned());
        app.editor_buffers
            .insert(path.into(), format!("edited {path}"));
        app.dirty_edits.insert(path.into());
    }
    for escape in [true, false] {
        assert!(request_close(&mut h));
        assert!(
            request_close(&mut h),
            "repeat close cannot bypass the dialog"
        );
        h.run_steps(2);
        if escape {
            h.key_press(egui::Key::Escape);
        } else {
            h.get_by_label("Keep editing").click();
        }
        h.run_steps(3);
        assert!(h.query_by_label("Discard edits and quit").is_none());
        for path in ["one.rs", "two.rs"] {
            assert!(h.state().dirty_edits.contains(path));
            assert_eq!(h.state().editor_buffers[path], format!("edited {path}"));
        }
    }
    assert!(request_close(&mut h));
    h.run_steps(2);
    h.get_by_label("Discard edits and quit").click();
    let mut close_sent = false;
    for _ in 0..4 {
        h.step();
        close_sent |= h.output().viewport_output[&egui::ViewportId::ROOT]
            .commands
            .contains(&egui::ViewportCommand::Close);
    }
    assert!(close_sent);
    assert!(!request_close(&mut h), "allow the confirmed quit");
}

#[test]
fn cancelling_quit_does_not_discard_a_pending_tab() {
    let mut h = harness();
    let app = h.state_mut();
    let path = "notes.rs";
    app.open_in_tabs(path.into());
    app.dirty_edits.insert(path.into());
    app.editor_buffers.insert(path.into(), "draft".into());
    app.request_close_tab(app.active_tab);
    h.run_steps(2);
    assert!(h.query_by_label("Discard").is_some());
    assert!(request_close(&mut h));
    h.run_steps(2);
    assert!(h.query_by_label("Discard").is_none());
    h.get_by_label("Keep editing").click();
    h.run_steps(3);
    assert_eq!(h.state().pending_close.as_deref(), Some(path));
    assert!(h.query_by_label("Discard").is_some());
    assert_eq!(h.state().editor_buffers[path], "draft");
}
