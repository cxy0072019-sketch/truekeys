//! PengVIn (a native Linux host, host::native) where the controls differ from a Windows host:
//! the mouse comes from the display server instead of window messages, and the keyboard device
//! carries keys no one pressed.
//!
//! PengVIn gives its own keyboard mode the mouse as keys: the buttons as F13-F17 and the wheel as
//! F18 / F19, whether that mode is on or not. They reach the game's keyboard table and, once the
//! keyboard is attached, its actions, where F13-F18 are the spare keys truekeys binds (a left click
//! would switch the menu tab, a right click start focus mode). They are dropped in front of the
//! game's key handler; the keys truekeys presses itself go into that handler directly.
//!
//! Its keyboard mode also puts a relay of its own in the keyboard device's subscriber list. It
//! writes only the list's head, and the game's attach goes by the tail, so attaching the keyboard
//! (lib.rs, KEYBIND) replaces it.

use alloc::vec::Vec;
use core::sync::atomic::{AtomicUsize, Ordering};

/// The keys PengVIn makes of the mouse.
pub fn mouse_key(code: u32) -> bool {
    (0x7C..=0x82).contains(&code)
}

/// Wayland fallback adapted from GW (@gw1337x), truekeys #202, 95223eb.
/// Keep ownership separate from aliases and native mouse buttons in virt_down.
#[derive(Default)]
pub struct Keyboard {
    blocked: Vec<u8>,
    ambiguous: Vec<u8>,
    pub forwarded: Vec<u16>,
}

fn keyboard_key(vk: u8) -> bool {
    vk >= 8 && !(0x7c..=0x87).contains(&vk)
}

impl Keyboard {
    /// An unmatched host key could be the same physical key under another
    /// layout. Don't add a second action or toggle the overlay on that guess.
    pub fn sample(&mut self, table: &[u8; 256], keys: &mut Vec<u8>) {
        keys.retain(|&vk| keyboard_key(vk));
        self.blocked.retain(|vk| keys.contains(vk));
        self.ambiguous.retain(|vk| keys.contains(vk));
        if !keys.is_empty() && (8..=255u8).any(|vk| {
            keyboard_key(vk) && table[usize::from(vk)] & 0x80 != 0 && !keys.contains(&vk)
        }) {
            // This can first show up a frame after the Wayland press.
            self.ambiguous.clone_from(keys);
        }
        keys.retain(|vk| !self.ambiguous.contains(vk));
    }

    /// No down reached the queue while the keyboard was missing. A new
    /// device may already deliver the same key itself when it attaches.
    pub fn queue(&mut self, dev: u8, active: bool, keys: &mut Vec<u16>) {
        if active && dev < 32 {
            keys.extend_from_slice(&self.forwarded);
        } else {
            self.forwarded.clear();
        }
    }

    /// Fill in the current step's copy only. Once the keyboard queue owns
    /// a missing key, keep it until release even if the table comes back.
    pub fn merge_native_keys(&mut self, table: &mut [u8; 256], keys: &[u8], configured: &[u16], active: bool, switch: Option<u16>) {
        if !active {
            self.blocked.clear();
            self.blocked.extend_from_slice(keys);
            self.forwarded.clear();
            return;
        }
        let wanted = |vk: u8| {
            keyboard_key(vk) && !self.blocked.contains(&vk)
                && switch != Some(u16::from(vk)) && configured.contains(&u16::from(vk))
        };
        self.forwarded.retain(|&code| keys.contains(&(code as u8)) && wanted(code as u8));
        for &vk in keys {
            if wanted(vk) && table[usize::from(vk)] & 0x80 == 0 {
                table[usize::from(vk)] |= 0x80;
                if !self.forwarded.contains(&u16::from(vk)) {
                    self.forwarded.push(u16::from(vk));
                }
            }
        }
    }
}

#[repr(C)]
pub struct RawEvent {
    /// Key code << 8 | device.
    packed: u32,
    _rest: [u32; 3],
}

type Handler = unsafe extern "system" fn(usize, *const RawEvent);

static HANDLER: AtomicUsize = AtomicUsize::new(0);

unsafe extern "system" fn keys(object: usize, event: *const RawEvent) {
    if mouse_key((*event).packed >> 8) {
        return;
    }
    core::mem::transmute::<usize, Handler>(HANDLER.load(Ordering::Relaxed))(object, event);
}

/// Puts [`keys`] in front of the handler of the keyboard `device`'s subscriber, if that is the
/// player's mapper with the game's own handler. Device: the list's head at +0x08; subscriber:
/// {object, handler, next}.
///
/// # Safety
/// The game's thread, after the keyboard was attached; `device` is the game's keyboard.
pub unsafe fn filter_keys(device: usize, mapper: usize, handler: usize) -> Result<(), &'static str> {
    let node = ((device + 8) as *const usize).read_volatile();
    if node < 0x1_0000 || node >> 47 != 0 || node & 7 != 0 {
        return Err("the keyboard has no subscriber");
    }
    let at = (node + 8) as *mut usize;
    if (node as *const usize).read_volatile() != mapper || at.read_volatile() != handler {
        return Err("the keyboard's first subscriber isn't the player's controls");
    }
    HANDLER.store(handler, Ordering::Release);
    at.write_volatile(keys as *const () as usize);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::AtomicU32;

    static GOT: AtomicU32 = AtomicU32::new(0);

    unsafe extern "system" fn game(object: usize, event: *const RawEvent) {
        assert_eq!(object, 0x1234_5678);
        GOT.store((*event).packed, Ordering::Relaxed);
    }

    #[test]
    fn the_wayland_keyboard_is_opt_in_on_pengvin_only() {
        use crate::config::Config;
        let option = "[options]\npengvin_wayland_keyboard = on\n";
        for (text, host, enabled, valid) in [
            ("", true, false, true),
            (option, false, false, true),
            (option, true, true, true),
            ("[options]\npengvin_wayland_keyboard = off\n", true, false, true),
            ("[options]\npengvin_wayland_keyboard = bad\n", true, false, false),
        ] {
            let (cfg, notes) = Config::parse_for_host(text, host);
            assert_eq!((cfg.pengvin_wayland_keyboard, notes.is_empty()), (enabled, valid));
        }
    }

    #[test]
    fn a_held_native_key_does_not_bounce_when_the_table_recovers() {
        let mut k = Keyboard::default();
        let mut keys = alloc::vec![9];
        for (direct, queued) in [(true, false), (false, true), (true, true), (false, true)] {
            let mut t = [0; 256];
            t[9] = if direct { 0x81 } else { 1 };
            k.sample(&t, &mut keys);
            k.merge_native_keys(&mut t, &keys, &[9], true, None);
            assert_eq!(t[9], 0x81);
            assert_eq!(k.forwarded.contains(&9), queued);
        }
        k.merge_native_keys(&mut [0; 256], &[], &[9], true, None);
        assert!(k.forwarded.is_empty());
    }

    #[test]
    fn missing_keyboard_cannot_claim_a_hold_on_its_replacement() {
        let mut k = Keyboard::default();
        let mut queue = Vec::new();
        let mut table = [0; 256];
        for dev in [u8::MAX, 12] {
            table[9] = if dev == 12 { 0x80 } else { 0 };
            k.merge_native_keys(&mut table, &[9], &[9], true, None);
            k.queue(dev, true, &mut queue);
        }
        assert!(queue.is_empty());
    }

    #[test]
    fn spares_mouse_unbound_and_conflicting_labels_stay_with_the_host() {
        let mut k = Keyboard::default();
        let mut t = [0; 256];
        let mut keys: Vec<u8> = (0..8).chain(0x7c..=0x87).chain([b'Z', b'J']).collect();
        let configured: Vec<u16> = (0..8).chain(0x7c..=0x87).chain([u16::from(b'Z')]).collect();
        t[0x7c] = 0x81;
        k.sample(&t, &mut keys);
        k.merge_native_keys(&mut t, &keys, &configured, true, None);
        assert_eq!(&k.forwarded, &[u16::from(b'Z')]);
        assert_eq!((t[0x7c], t[b'J' as usize], t[b'Z' as usize]), (0x81, 0, 0x80));
        // A conflicting native report can arrive after the fallback started.
        for direct in [true, false] {
            let mut vk = alloc::vec![b'Z'];
            let mut table = [0; 256];
            if direct {
                table[b'Y' as usize] = 0x80;
            }
            k.sample(&table, &mut vk);
            assert!(vk.is_empty());
            k.merge_native_keys(&mut table, &vk, &configured, true, None);
            assert_eq!(table[b'Z' as usize], 0);
            assert!(k.forwarded.is_empty());
        }
    }

    #[test]
    fn a_key_from_the_overlay_needs_a_new_press_in_game() {
        let mut k = Keyboard::default();
        let mut t = [0; 256];
        for (active, sample) in [(false, &[9, 0x77][..]), (false, &[9]), (true, &[9]), (true, &[])] {
            let mut keys = sample.to_vec();
            k.sample(&t, &mut keys);
            k.merge_native_keys(&mut t, &keys, &[9, 0x77], active, Some(0x77));
            assert!(k.forwarded.is_empty());
            assert_eq!(t, [0; 256]);
        }
        let mut keys = alloc::vec![9, 0x77];
        k.sample(&t, &mut keys);
        k.merge_native_keys(&mut t, &keys, &[9, 0x77], true, Some(0x77));
        assert_eq!(&k.forwarded, &[9]);
    }

    #[test]
    fn mouse_keys_dont_reach_the_game() {
        let (mapper, handler) = (0x1234_5678usize, game as *const () as usize);
        let node = [mapper, handler, 0];
        let device = [0usize, node.as_ptr() as usize, 0];
        let d = device.as_ptr() as usize;
        // SAFETY: our own device and subscriber, laid out as the game's.
        unsafe {
            assert!(filter_keys(d, 1, handler).is_err());
            assert!(filter_keys(d, mapper, 1).is_err());
            filter_keys(d, mapper, handler).unwrap();
            let call: Handler = core::mem::transmute(core::ptr::read_volatile(&node[1]));
            for (key, passes) in [(0x7Bu32, true), (0x7C, false), (0x82, false), (0x83, true), (0x41, true)] {
                GOT.store(0, Ordering::Relaxed);
                call(mapper, &RawEvent { packed: key << 8, _rest: [7, 0, 0] });
                assert_eq!(GOT.load(Ordering::Relaxed) != 0, passes, "{key:#x}");
            }
        }
        assert!(unsafe { filter_keys([0usize; 3].as_ptr() as usize, mapper, handler) }.is_err());
    }
}
