// SPDX-License-Identifier: GPL-3.0-only
//! Fork-only Linux layout test for the PengVIn candidate inspired by
//! GW's keyboard work in FiveNine/truekeys#202 (95223eb).
//! The keyboard module is a standalone snapshot. Exercise XKB and keymap
//! descriptors, without connecting to a display or reading input devices.
#![cfg(all(target_arch = "x86_64", target_os = "linux"))]
#![allow(dead_code)]
extern crate alloc;
use core::ffi::{c_void, CStr};
type Arg = u64;
type Obj = *mut c_void;

#[link(name = "dl")]
extern "C" {
    fn dlopen(name: *const i8, flags: i32) -> Obj;
    fn dlsym(lib: Obj, name: *const i8) -> Obj;
    fn memfd_create(name: *const i8, flags: u32) -> i32;
    fn write(fd: i32, bytes: *const u8, len: usize) -> isize;
    fn close(fd: i32) -> i32;
    fn free(ptr: Obj);
}
struct Library(Obj);
impl Library {
    fn open(name: &CStr, loaded_only: bool) -> Option<Self> {
        let lib = unsafe { dlopen(name.as_ptr().cast(), 2 | if loaded_only { 4 } else { 0 }) };
        (!lib.is_null()).then_some(Self(lib))
    }
    fn get(&self, name: &CStr) -> usize {
        unsafe { dlsym(self.0, name.as_ptr().cast()) as usize }
    }
}

macro_rules! functions {
    ($lib:expr, $type:ident { $($field:ident = $name:literal),* $(,)? } $($rest:tt)*) => {{
        $(
            let $field = $lib.get($name);
            if $field == 0 {
                return Err(concat!("a function is missing: ", stringify!($field)));
            }
        )*
        #[allow(clippy::missing_transmute_annotations, integer_to_ptr_transmutes)]
        $type { $($field: core::mem::transmute($field)),* $($rest)* }
    }};
}

mod os {
    unsafe fn syscall(n: usize, a: [usize; 6]) -> isize {
        let r: isize;
        core::arch::asm!(
            "syscall",
            inlateout("rax") n as isize => r,
            in("rdi") a[0], in("rsi") a[1], in("rdx") a[2], in("r10") a[3], in("r8") a[4], in("r9") a[5],
            lateout("rcx") _, lateout("r11") _,
            options(nostack)
        );
        r
    }

    pub(super) fn read_keymap(fd: i32, text: &mut [u8]) -> bool {
        const SYS_PREAD64: usize = 17;
        // SAFETY: a descriptor received from the compositor and our own writable buffer.
        let n = unsafe {
            syscall(
                SYS_PREAD64,
                [fd as usize, text.as_mut_ptr() as usize, text.len(), 0, 0, 0],
            )
        };
        n == text.len() as isize
    }
}
mod keyboard {
    //! The optional Wayland keyboard on PengVIn. Read labels from the seat's own
    //! XKB keymap. Never infer a letter from the position on a US keyboard.

    use super::{os, Arg, Library};
    use alloc::vec::Vec;

    type Object = *mut core::ffi::c_void;
    struct Xkb {
        context: unsafe extern "sysv64" fn(u32) -> Object,
        drop_context: unsafe extern "sysv64" fn(Object),
        keymap: unsafe extern "sysv64" fn(Object, *const u8, usize, u32, u32) -> Object,
        drop_map: unsafe extern "sysv64" fn(Object),
        layouts: unsafe extern "sysv64" fn(Object) -> u32,
        groups: unsafe extern "sysv64" fn(Object, u32) -> u32,
        symbols: unsafe extern "sysv64" fn(Object, u32, u32, u32, *mut *const u32) -> i32,
    }

    pub(super) struct Keyboard {
        api: Xkb,
        map: Object,
        keys: Keys,
    }

    impl Keyboard {
        pub(super) unsafe fn open() -> Result<Self, &'static str> {
            // Only reuse the host's library. The pointer still works without it.
            let lib =
                Library::open(c"libxkbcommon.so.0", true).ok_or("libxkbcommon is not loaded")?;
            let api = functions!(lib, Xkb {
                context = c"xkb_context_new",
                drop_context = c"xkb_context_unref",
                keymap = c"xkb_keymap_new_from_buffer",
                drop_map = c"xkb_keymap_unref",
                layouts = c"xkb_keymap_num_layouts",
                groups = c"xkb_keymap_num_layouts_for_key",
                symbols = c"xkb_keymap_key_get_syms_by_level",
            });
            Ok(Self {
                api,
                map: core::ptr::null_mut(),
                keys: Keys::default(),
            })
        }

        pub(super) fn unplug(&mut self) {
            self.keys.leave();
            self.clear_map();
        }

        fn clear_map(&mut self) {
            self.keys.block();
            self.keys.group = None;
            if !self.map.is_null() {
                // SAFETY: our sole reference, acquired by keymap below.
                unsafe { (self.api.drop_map)(self.map) };
                self.map = core::ptr::null_mut();
            }
        }

        unsafe fn keymap(&mut self, format: u32, fd: i32, size: usize) {
            self.clear_map();
            // XKB_V1 includes the terminating NUL. Read from offset zero without
            // changing the sender's offset or mapping an untrusted length.
            if format != 1 || fd < 0 || !(2..=1024 * 1024).contains(&size) {
                return;
            }
            let mut text = alloc::vec![0u8; size];
            if !os::read_keymap(fd, &mut text)
                || core::ffi::CStr::from_bytes_with_nul(&text).is_err()
            {
                return;
            }
            // The compositor provides the entire map. No local includes or environment defaults.
            const NO_DEFAULT_INCLUDES: u32 = 1;
            const NO_ENVIRONMENT_NAMES: u32 = 2;
            let ctx = (self.api.context)(NO_DEFAULT_INCLUDES | NO_ENVIRONMENT_NAMES);
            if !ctx.is_null() {
                self.map = (self.api.keymap)(ctx, text.as_ptr(), size - 1, 1, 0);
                (self.api.drop_context)(ctx);
            }
        }

        pub(super) unsafe fn event(&mut self, event: u32, args: *const Arg) {
            let u = |i| args.add(i).cast::<u32>().read();
            match event {
                0 => self.keymap(u(0), u(1) as i32, u(2) as usize),
                1 => self
                    .keys
                    .enter(args.add(1).read(), args.add(2).read() as *const Array),
                2 => self.keys.leave(),
                3 => {
                    let (map, api) = (self.map, &self.api);
                    self.keys.key(u(2), u(3), |code, group| {
                        // wl_keyboard codes are evdev, XKB keycodes start eight higher.
                        let key = code.checked_add(8)?;
                        let n = (api.groups)(map, key);
                        let layout = if n == 1 {
                            0
                        } else if group < n {
                            group
                        } else {
                            return None;
                        };
                        label(|level| {
                            let mut symbols = core::ptr::null();
                            let count = (api.symbols)(map, key, layout, level, &mut symbols);
                            (count == 1 && !symbols.is_null()).then(|| symbols.read())
                        })
                    });
                }
                // A key keeps its label through Shift, Ctrl, Alt and CapsLock.
                // The effective group changes the layout, so require fresh presses.
                4 if !self.map.is_null() => {
                    let group = u(4);
                    self.keys
                        .layout((group < (self.api.layouts)(self.map)).then_some(group));
                }
                _ => {}
            }
        }

        pub(super) fn pointer(&mut self, surface: u64) {
            self.keys.pointer = surface;
            self.keys.check_window();
        }

        pub(super) fn sample(&mut self) -> Vec<u8> {
            self.keys.sample()
        }
    }

    impl Drop for Keyboard {
        fn drop(&mut self) {
            self.clear_map();
        }
    }

    #[repr(C)]
    struct Array {
        size: usize,
        alloc: usize,
        data: *const u32,
    }

    const KEY_COUNT: u32 = 0x300; // Linux input-event-codes.h, KEY_CNT

    #[derive(Default)]
    struct Keys {
        pointer: u64,
        surface: u64,
        window: u64,
        group: Option<u32>,
        // Resolve once on press. None means wait for release, including keys held on entry.
        held: Vec<(u32, Option<u8>)>,
        taps: Vec<u8>,
    }

    impl Keys {
        /// Compare identities only. Never dereference a host surface, and
        /// never move the fallback to another window on this connection.
        fn check_window(&mut self) {
            if self.window == 0 && self.pointer == self.surface {
                self.window = self.surface;
            }
            if !self.same_window() {
                self.block();
            }
        }

        fn same_window(&self) -> bool {
            self.surface != 0 && self.surface == self.pointer && self.surface == self.window
        }

        fn leave(&mut self) {
            self.surface = 0;
            self.group = None;
            self.held.clear();
            self.taps.clear();
        }

        unsafe fn enter(&mut self, surface: u64, keys: *const Array) {
            self.leave();
            let Some(a) = keys.as_ref() else { return };
            if a.size > KEY_COUNT as usize * 4
                || a.size % 4 != 0
                || (a.size != 0 && a.data.is_null())
            {
                return;
            }
            self.surface = surface;
            self.check_window();
            for i in 0..a.size / 4 {
                self.held.push((a.data.add(i).read_unaligned(), None));
            }
        }

        fn layout(&mut self, group: Option<u32>) {
            if self.group != group {
                self.block();
                self.group = group;
            }
        }

        fn block(&mut self) {
            self.taps.clear();
            for (_, key) in &mut self.held {
                *key = None;
            }
        }

        fn key(&mut self, code: u32, state: u32, resolve: impl FnOnce(u32, u32) -> Option<u8>) {
            if self.surface == 0 || code >= KEY_COUNT {
                return;
            }
            match state {
                0 => self.held.retain(|&(c, _)| c != code),
                1 if !self.held.iter().any(|&(c, _)| c == code) => {
                    let vk = self
                        .group
                        .filter(|_| self.same_window())
                        .and_then(|group| resolve(code, group));
                    if let Some(v) = vk {
                        if !self.taps.contains(&v) {
                            self.taps.push(v);
                        }
                    }
                    self.held.push((code, vk));
                }
                _ => {}
            }
        }

        fn sample(&mut self) -> Vec<u8> {
            let mut keys = core::mem::take(&mut self.taps);
            keys.extend(self.held.iter().filter_map(|&(_, vk)| vk));
            keys.sort_unstable();
            keys.dedup();
            keys
        }
    }

    /// Level zero is the printed key, not a typed character. On layouts such
    /// as French AZERTY the number row has digits on level one instead.
    fn label(symbol: impl Fn(u32) -> Option<u32>) -> Option<u8> {
        let base = symbol(0)?;
        if let Ok(c) = u8::try_from(base) {
            if c.is_ascii_alphanumeric() {
                return Some(c.to_ascii_uppercase());
            }
        }
        if (0x20..=0xff).contains(&base) {
            if let Some(digit @ 0x30..=0x39) = symbol(1) {
                return Some(digit as u8);
            }
        }
        Some(match base {
            0xff08 => 0x08,
            0xff09 => 0x09,
            0xff0d | 0xff8d => 0x0d,
            0xff13 => 0x13,
            0xffe5 => 0x14,
            0xff1b => 0x1b,
            0x20 => 0x20,
            0xff55 => 0x21,
            0xff56 => 0x22,
            0xff57 => 0x23,
            0xff50 => 0x24,
            0xff51..=0xff54 => 0x25 + (base - 0xff51) as u8,
            0xff63 => 0x2d,
            0xffff => 0x2e,
            0xffb0..=0xffb9 => 0x60 + (base - 0xffb0) as u8,
            // The numeric keypad also has navigation symbols with NumLock off.
            0xff95..=0xff9e => [0x67, 0x64, 0x68, 0x66, 0x62, 0x69, 0x63, 0x61, 0x65, 0x60]
                [(base - 0xff95) as usize],
            0xffaa => 0x6a,
            0xffab => 0x6b,
            0xffad => 0x6d,
            0xffae | 0xffac | 0xff9f => 0x6e,
            0xffaf => 0x6f,
            0xffbe..=0xffc9 => 0x70 + (base - 0xffbe) as u8, // F1-F12 only
            0xffe1..=0xffe4 => 0xa0 + (base - 0xffe1) as u8, // left/right Shift and Ctrl
            0xffe9 => 0xa4,
            0xffea => 0xa5, // left/right Alt
            0x3b => 0xba,
            0x3d => 0xbb,
            0x2c => 0xbc,
            0x2d => 0xbd,
            0x2e => 0xbe,
            0x2f => 0xbf,
            0x60 => 0xc0,
            0x5b => 0xdb,
            0x5c => 0xdc,
            0x5d => 0xdd,
            0x27 => 0xde,
            _ => return None,
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn labels_come_from_the_active_layout_not_the_evdev_position() {
            let mut keys = Keys {
                window: 1,
                surface: 1,
                pointer: 1,
                ..Keys::default()
            };
            for (code, group, symbol, vk) in [
                (21, 0, 'y', b'Y'),
                (21, 1, 'z', b'Z'),
                (44, 1, 'y', b'Y'),
                (17, 2, 'z', b'Z'),
                (16, 2, 'a', b'A'),
                (17, 3, ',', 0xbc),
            ] {
                keys.layout(Some(group));
                keys.key(code, 1, |c, g| {
                    assert_eq!((c, g), (code, group));
                    label(|level| (level == 0).then_some(symbol as u32))
                });
                assert_eq!(keys.sample(), [vk]);
                keys.key(code, 0, |_, _| panic!());
                assert!(keys.sample().is_empty());
            }
            assert_eq!(
                label(|level| Some([0x00e9, 0x32][level as usize])),
                Some(b'2')
            );
            for (symbol, vk) in [
                (0xffe1, 0xa0),
                (0xffe2, 0xa1),
                (0xffe3, 0xa2),
                (0xffe4, 0xa3),
                (0xffe9, 0xa4),
                (0xffea, 0xa5),
                (0xff53, 0x27),
                (0xff98, 0x66),
            ] {
                assert_eq!(label(|_| Some(symbol)), Some(vk));
            }
            for symbol in (0xffca..=0xffd5).chain([0xfe03, 0x06ca, 0xffeb, 0]) {
                assert_eq!(label(|_| Some(symbol)), None);
            }
        }

        #[test]
        fn no_stale_holds_or_repeats_across_window_and_layout_changes() {
            let mut keys = Keys {
                pointer: 1,
                ..Keys::default()
            };
            let held = [15u32];
            let array = Array {
                size: 4,
                alloc: 4,
                data: held.as_ptr(),
            };
            // SAFETY: the array and its single evdev code are live for the call.
            unsafe { keys.enter(1, &array) };
            keys.layout(Some(0));
            keys.key(15, 1, |_, _| panic!());
            assert!(keys.sample().is_empty());
            keys.key(15, 0, |_, _| panic!());
            keys.key(15, 1, |_, _| Some(9));
            for state in [1, 2, 99] {
                keys.key(15, state, |_, _| panic!());
            }
            assert_eq!(keys.sample(), [9]);
            keys.layout(Some(1));
            keys.key(15, 1, |_, _| panic!());
            assert!(keys.sample().is_empty());
            keys.key(33, 1, |_, _| Some(70));
            keys.leave();
            assert!(keys.sample().is_empty());
            keys.pointer = 2;
            unsafe { keys.enter(2, &array) };
            keys.layout(Some(0));
            keys.key(33, 1, |_, _| panic!());
            assert!(keys.sample().is_empty());
        }

        #[test]
        fn one_tap_between_samples_and_two_sources_of_enter() {
            let mut keys = Keys {
                window: 1,
                surface: 1,
                pointer: 1,
                group: Some(0),
                ..Keys::default()
            };
            keys.key(28, 1, |_, _| Some(13));
            keys.key(28, 0, |_, _| panic!());
            assert_eq!(keys.sample(), [13]);
            assert!(keys.sample().is_empty());
            for code in [28, 96] {
                keys.key(code, 1, |_, _| Some(13));
            }
            assert_eq!(keys.sample(), [13]);
            keys.key(28, 0, |_, _| panic!());
            assert_eq!(keys.sample(), [13]);
            keys.key(96, 0, |_, _| panic!());
            assert!(keys.sample().is_empty());
        }
    }
}
#[repr(C)]
struct Names {
    rules: *const i8,
    model: *const i8,
    layout: *const i8,
    variant: *const i8,
    options: *const i8,
}
#[repr(C)]
struct Array {
    size: usize,
    alloc: usize,
    data: *const u32,
}

unsafe fn event(k: &mut keyboard::Keyboard, event: u32, args: &[u64]) {
    k.event(event, args.as_ptr());
}

#[test]
fn system_keymaps() {
    assert!(
        cfg!(all(target_os = "linux", target_arch = "x86_64")),
        "Linux x86-64 only"
    );
    let lib = Library::open(c"libxkbcommon.so.0", false).expect("libxkbcommon.so.0 is required");
    macro_rules! symbol {
        ($name:literal,$ty:ty) => {{
            let p = lib.get($name);
            assert_ne!(p, 0);
            core::mem::transmute::<usize, $ty>(p)
        }};
    }
    unsafe {
        let context = symbol!(c"xkb_context_new", unsafe extern "C" fn(u32) -> Obj);
        let append = symbol!(
            c"xkb_context_include_path_append",
            unsafe extern "C" fn(Obj, *const i8) -> i32
        );
        let names = symbol!(
            c"xkb_keymap_new_from_names",
            unsafe extern "C" fn(Obj, *const Names, u32) -> Obj
        );
        let serialize = symbol!(
            c"xkb_keymap_get_as_string",
            unsafe extern "C" fn(Obj, u32) -> *mut i8
        );
        let release_map = symbol!(c"xkb_keymap_unref", unsafe extern "C" fn(Obj));
        let release_context = symbol!(c"xkb_context_unref", unsafe extern "C" fn(Obj));
        let ctx = context(1 | 2);
        assert!(!ctx.is_null());
        assert_eq!(
            append(ctx, c"/usr/share/X11/xkb".as_ptr()),
            1,
            "install xkeyboard-config"
        );
        let mut k = keyboard::Keyboard::open().unwrap();
        k.pointer(1);
        let empty = Array {
            size: 0,
            alloc: 0,
            data: core::ptr::null(),
        };
        for (layout, variant, group, cases) in [
            (
                c"us",
                c"",
                0,
                &[
                    (21, b'Y'),
                    (44, b'Z'),
                    (42, 0xa0),
                    (54, 0xa1),
                    (29, 0xa2),
                    (97, 0xa3),
                    (56, 0xa4),
                    (100, 0xa5),
                    (15, 9),
                    (106, 0x27),
                    (77, 0x66),
                ][..],
            ),
            (c"de", c"", 0, &[(21, b'Z'), (44, b'Y'), (15, 9)][..]),
            (
                c"fr",
                c"",
                0,
                &[(17, b'Z'), (16, b'A'), (3, b'2'), (15, 9)][..],
            ),
            (c"us", c"dvorak", 0, &[(17, 0xbc), (15, 9)][..]),
            (c"us,de", c"", 1, &[(21, b'Z'), (44, b'Y'), (15, 9)][..]),
        ] {
            let r = Names {
                rules: c"evdev".as_ptr(),
                model: c"pc105".as_ptr(),
                layout: layout.as_ptr(),
                variant: variant.as_ptr(),
                options: c"".as_ptr(),
            };
            let map = names(ctx, &r, 0);
            assert!(!map.is_null());
            let text = serialize(map, 1);
            assert!(!text.is_null());
            let data = CStr::from_ptr(text).to_bytes_with_nul();
            let fd = memfd_create(c"truekeys-layout".as_ptr(), 1);
            assert!(fd >= 0);
            let len = data.len();
            assert_eq!(write(fd, data.as_ptr(), len), len as isize);
            free(text.cast());
            release_map(map);
            // The descriptor's shared offset is at EOF. The production code must pread from zero.
            event(&mut k, 0, &[1, fd as u64, len as u64]);
            assert_eq!(close(fd), 0);
            event(&mut k, 1, &[0, 1, &empty as *const _ as u64]);
            event(&mut k, 4, &[0, 0, 0, 0, group]);
            for &(code, vk) in cases {
                event(&mut k, 3, &[0, 0, code, 1]);
                assert_eq!(k.sample(), [vk], "{layout:?}/{variant:?}, code={code}");
                event(&mut k, 4, &[0, 1, 0, 0, group]);
                assert_eq!(k.sample(), [vk]);
                event(&mut k, 3, &[0, 0, code, 0]);
                assert!(k.sample().is_empty());
            }
            // Changing the layout while a key is held must not turn
            // it into a press of a different key.
            if layout == c"us,de" {
                event(&mut k, 3, &[0, 0, 21, 1]);
                assert_eq!(k.sample(), [b'Z']);
                event(&mut k, 4, &[0, 0, 0, 0, 0]);
                assert!(k.sample().is_empty());
                event(&mut k, 3, &[0, 0, 21, 0]);
                event(&mut k, 3, &[0, 0, 21, 1]);
                assert_eq!(k.sample(), [b'Y']);
            }
            event(&mut k, 2, &[0, 1]);
            assert!(k.sample().is_empty());
            // Leave a key down on entry. The fallback must wait for release.
            let held = [15u32];
            let entry = Array {
                size: 4,
                alloc: 4,
                data: held.as_ptr(),
            };
            event(&mut k, 1, &[0, 1, &entry as *const _ as u64]);
            event(&mut k, 4, &[0, 0, 0, 0, group]);
            event(&mut k, 3, &[0, 0, 15, 1]);
            assert!(k.sample().is_empty());
            event(&mut k, 3, &[0, 0, 15, 0]);
            event(&mut k, 3, &[0, 0, 15, 1]);
            assert_eq!(k.sample(), [9]);
            // A partial keymap invalidates the previous mapping.
            let short = memfd_create(c"truncated-map".as_ptr(), 1);
            assert!(short >= 0);
            event(&mut k, 0, &[1, short as u64, len as u64]);
            assert_eq!(close(short), 0);
            event(&mut k, 4, &[0, 0, 0, 0, group]);
            event(&mut k, 3, &[0, 0, 15, 0]);
            event(&mut k, 3, &[0, 0, 15, 1]);
            assert!(k.sample().is_empty());
            event(&mut k, 2, &[0, 1]);
            println!(
                "{layout:?} {variant:?} group={group}: {} key labels and releases",
                cases.len()
            );
        }
        k.unplug();
        release_context(ctx);
    }
}
