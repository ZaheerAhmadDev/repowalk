# Keep a journey source link separate from wrapping controls

At 365 points wide, a click centered on the selected source link in the wrapped step controls failed to emit the expected source action. The same test passed after giving the link its own row. Keep a narrow-width interaction in `cargo test --locked -p repowalk-gui atlas::evidence`. Checking only the visible file and line would have missed the failure.
