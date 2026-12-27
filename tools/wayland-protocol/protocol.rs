// Compiled as a child of native::pointer in an isolated test executable.
use super::*;

pub(super) static REGISTRY_PROXY: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());

extern "C" {
    pub(super) fn qa_open() -> Proxy;
    fn qa_transfer();
    fn qa_over(enter: i32);
    fn qa_key(code: u32, state: u32);
    fn qa_group(group: u32);
    fn qa_host_dispatch();
    fn qa_focus(enter: i32);
    fn qa_capability(present: i32);
    fn qa_check_keyboard(gets: u32, releases: u32);
    fn qa_hangup();
    fn qa_close(pointer: Proxy, keys: Proxy, seat: Proxy, registry: Proxy, queue: Proxy);
}

fn poll_alive() {
    assert!(LISTENER.load(Acquire).is_null());
    assert!(poll().is_empty());
    assert!(LISTENER.load(Acquire).is_null());
    assert!(SOURCE.lock().is_some());
}

fn check_loss(focus: bool) {
    assert_eq!(focused(), focus);
    assert!(take_focus_loss());
    assert!(!take_focus_loss());
}

#[test]
fn private_queue_keyboard_and_disconnect() {
    // SAFETY: one test, one thread, one socketpair owned by the fixture. Only Wayland::start
    // is called, so a failed setup cannot start X11. The fixture never opens a named display.
    unsafe {
        assert!(os::init(), "native host could not resolve libc");
        let w = Wayland::start(true).expect("private Wayland setup");
        assert!(w.keys.is_some());
        assert!(!w.queue.is_null());
        *SOURCE.lock() = Some(Source::Wayland(w));
        poll_alive(); // No socket read yet.

        qa_transfer(); // Both registries now have pending globals.
        poll_alive();
        assert!(matches!(&*SOURCE.lock(), Some(Source::Wayland(w)) if !w.seat.is_null()));
        qa_host_dispatch(); // Only now should the host's surface be requested.

        qa_transfer(); // Host creates a surface. The seat advertises a keyboard.
        poll_alive();
        qa_transfer(); // Server creates a keyboard and sends enter.
        qa_check_keyboard(1, 0);
        assert!(!focused());
        poll_alive();
        assert!(focused());
        assert!(!take_focus_loss());

        // These are events from the paired test compositor only.
        // The same physical position is Y in US and Z in German.
        qa_key(21, 1);
        qa_transfer();
        assert_eq!(poll(), [b'Y']);
        assert_eq!(poll(), [b'Y']);
        qa_group(1);
        qa_transfer();
        poll_alive(); // no new key until release
        qa_key(21, 0);
        qa_key(21, 1);
        qa_transfer();
        assert_eq!(poll(), [b'Z']);
        qa_over(0);
        qa_transfer();
        poll_alive();
        qa_over(1);
        qa_transfer();
        poll_alive(); // cannot reactivate the old press on pointer return
        qa_key(21, 0);
        qa_key(30, 1);
        qa_key(30, 0);
        qa_transfer();
        assert_eq!(poll(), [b'A']); // complete tap between samples
        poll_alive();
        qa_key(21, 1);
        qa_transfer();
        assert_eq!(poll(), [b'Z']);

        button(0, true);
        wheel(120);
        moved(256, -256);
        assert_eq!(button_down(1), Some(true));
        qa_focus(0);
        qa_focus(1);
        qa_transfer();
        poll_alive();
        check_loss(true);
        assert_eq!(button_down(1), Some(false));
        assert_eq!(
            (crate::os::take_presses(), take_wheel(), take_motion()),
            (0, 0, (0, 0))
        );

        qa_focus(0);
        qa_transfer();
        poll_alive();
        check_loss(false);
        qa_focus(1);
        qa_transfer();
        poll_alive();
        assert!(focused());

        qa_over(0); // keyboard removal must also lose focus here
        qa_capability(0);
        qa_transfer();
        poll_alive();
        check_loss(false);
        qa_transfer(); // Process wl_keyboard.release before re-advertising the capability.
        qa_check_keyboard(1, 1);
        poll_alive();

        qa_capability(1);
        qa_transfer();
        poll_alive();
        assert!(!focused());
        qa_transfer();
        qa_check_keyboard(2, 1);
        poll_alive();
        assert!(focused());
        assert!(!take_focus_loss());

        // Keep the local handles for fixture cleanup after the real poll drops SOURCE.
        qa_over(1);
        qa_key(21, 1);
        qa_transfer();
        assert_eq!(poll(), [b'Y']); // unplugging discarded the old group

        let (pointer, keys, seat, queue) = match &*SOURCE.lock() {
            Some(Source::Wayland(w)) => (w.pointer, w.keyboard, w.seat, w.queue),
            _ => panic!("no Wayland source"),
        };
        let registry = REGISTRY_PROXY.load(Relaxed);
        assert!(!keys.is_null() && !registry.is_null());
        qa_hangup();
        poll();
        assert!(LISTENER.load(Acquire).is_null());
        assert!(SOURCE.lock().is_none());
        check_loss(false);
        qa_close(pointer, keys, seat, registry, queue);
    }
}
