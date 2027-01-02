Notes on front.rs: what fills the screen is in front of the taskbar.

## file
at: file
kind: rationale pitfall
hash: d1f0096bd0cf
up: 0db4ad48

**Windows decides by itself when its taskbar makes way for a window that fills the screen, and now and then it doesn't**, mostly as somebody comes back to it with Alt and Tab. Then the taskbar lies over the picture until they go away and come again. winit marks such a window for the taskbar, but only as it becomes one.

So a borderless window is "always on top" while it has the focus, which the taskbar can't cover. [[crates/winter-app/src/run.rs#events]] says when the focus comes and goes, and [[crates/winter-app/src/run.rs#frame]] when the window begins or stops to fill the screen. An exclusive one needs none of this.

**It goes right over the taskbar and not to the very top**, or it would cover small windows that somebody keeps over everything, such as a player for music. Those that lie under the taskbar are covered all the same. With a screen for each there are several taskbars, and it goes over the first.

**As the focus goes it has to go behind the window that was chosen.** Taking "always on top" away puts a window in front of all that aren't, so it would cover just what somebody went to. If that is always on top itself, such as the pictures that Alt and Tab shows, nothing is to be done: whatever is chosen there comes to the front by itself afterwards.

It calls Windows itself, as winit has no way to put one window behind another, and a library for a few functions would be a new dependency.
