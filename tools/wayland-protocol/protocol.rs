// Compiled as a child of native::pointer in an isolated test executable.
use super::*;

pub(super) static REGISTRY_PROXY: AtomicPtr<c_void> = AtomicPtr::new(core::ptr::null_mut());

extern "C" {
    pub(super) fn qa_open() -> Proxy;
    fn qa_transfer();
    fn qa_host_dispatch();
    fn qa_focus(enter: i32);
    fn qa_capability(present: i32);
    fn qa_check_keyboard(gets: u32, releases: u32);
    fn qa_hangup();
    fn qa_close(keys: Proxy, seat: Proxy, registry: Proxy, queue: Proxy);
}

fn poll_alive() {
    assert!(LISTENER.load(Acquire).is_null());
    poll();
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
        let w = Wayland::start().expect("private Wayland setup");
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
        let (keys, seat, queue) = match &*SOURCE.lock() {
            Some(Source::Wayland(w)) => (w.keyboard, w.seat, w.queue),
            _ => panic!("no Wayland source"),
        };
        let registry = REGISTRY_PROXY.load(Relaxed);
        assert!(!keys.is_null() && !registry.is_null());
        qa_hangup();
        poll();
        assert!(LISTENER.load(Acquire).is_null());
        assert!(SOURCE.lock().is_none());
        check_loss(false);
        qa_close(keys, seat, registry, queue);
    }
}
