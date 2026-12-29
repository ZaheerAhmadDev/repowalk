# Verify rendered labels and actual hit targets

In egui 0.36 strong labels take their foreground from the active widget style.
A white foreground can pass an accent contrast check while disappearing on
ordinary light surfaces. Check the applied Visuals in both themes.

A row background can respond to clicks while its child text intercepts them.
Exercise the filename itself with a pointer, in addition to keyboard and
accessibility activation. Disable label selection inside the clickable row
only. Keep source and other content selectable.
