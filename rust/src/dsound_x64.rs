//! DirectSound in the 64-bit build.
//!
//! The game reads the object's method table as 4-byte addresses; the one Windows gives has 8. The game gets an object
//! of ours with a table of its own, and each method it uses passes the call on.

use core::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::OnceLock;

/// What the game holds: the 4-byte method table, then the Windows object.
#[repr(C)]
struct Object {
    table: u32,
    real: *mut c_void,
    /// a locked buffer above 4 GB: Windows' address and the copy the game fills
    locked: Option<(*mut c_void, Vec<u8>)>,
}

/// DirectSoundCreate (dsound.dll's ordinal 1), kept by `create`'s installation.
static CREATE: AtomicUsize = AtomicUsize::new(0);

pub fn wrap(real_create: usize) -> usize {
    CREATE.store(real_create, Relaxed);
    create as *const () as usize
}

unsafe fn object(methods: u32, real: *mut c_void) -> u32 {
    Box::into_raw(Box::new(Object { table: methods, real, locked: None })) as u32
}

unsafe fn real(this: u32) -> *mut c_void {
    (*(this as *const Object)).real
}

/// Method `k` of the Windows object.
unsafe fn method(real: *mut c_void, k: usize) -> usize {
    *(*(real as *const *const usize)).add(k)
}

macro_rules! call {
    ($this:expr, $k:expr, ($($t:ty),*), ($($a:expr),*)) => {{
        let r = real($this);
        let f: unsafe extern "system" fn(*mut c_void $(, $t)*) -> i32 = core::mem::transmute(method(r, $k));
        f(r $(, $a)*)
    }};
}

unsafe extern "system" fn create(guid: u32, out: u32, _outer: u32) -> i32 {
    let f: unsafe extern "system" fn(*const c_void, *mut *mut c_void, *mut c_void) -> i32 = core::mem::transmute(CREATE.load(Relaxed));
    let mut device = core::ptr::null_mut();
    let r = f(guid as *const c_void, &mut device, core::ptr::null_mut());
    *(out as *mut u32) = if r == 0 { object(tables().0, device) } else { 0 };
    r
}

unsafe extern "system" fn unused(_this: u32) -> i32 {
    crate::registro::linha("x64: a DirectSound method the game does not use was called");
    0x8000_4001_u32 as i32 // E_NOTIMPL
}

unsafe extern "system" fn release(this: u32) -> i32 {
    let left = call!(this, 2, (), ());
    drop(Box::from_raw(this as *mut Object));
    left
}

unsafe extern "system" fn set_cooperative_level(this: u32, window: i32, level: u32) -> i32 {
    call!(this, 6, (isize, u32), (window as isize, level))
}

/// DSBUFFERDESC (its first version, 20 bytes): size, flags, bytes, reserved, the wave format.
unsafe extern "system" fn create_sound_buffer(this: u32, desc: u32, out: u32, _outer: u32) -> i32 {
    let d = core::slice::from_raw_parts(desc as *const u32, 5);
    let wide: [u32; 6] = [24, d[1], d[2], d[3], d[4], 0];
    let mut buffer: *mut c_void = core::ptr::null_mut();
    let r = call!(this, 3, (*const u32, *mut *mut c_void, *mut c_void), (wide.as_ptr(), &mut buffer, core::ptr::null_mut()));
    *(out as *mut u32) = if r == 0 { object(tables().1, buffer) } else { 0 };
    r
}

unsafe extern "system" fn get_status(this: u32, status: u32) -> i32 {
    call!(this, 9, (*mut u32), (status as *mut u32))
}

#[allow(clippy::too_many_arguments)]
unsafe extern "system" fn lock(this: u32, offset: u32, bytes: u32, data: u32, size: u32, _data2: u32, _size2: u32, flags: u32) -> i32 {
    let mut p: *mut c_void = core::ptr::null_mut();
    let r = call!(this, 11, (u32, u32, *mut *mut c_void, *mut u32, *mut c_void, *mut c_void, u32),
        (offset, bytes, &mut p, size as *mut u32, core::ptr::null_mut(), core::ptr::null_mut(), flags));
    if r == 0 && p as usize >> 32 != 0 {
        let mut copy = vec![0u8; *(size as *const u32) as usize];
        *(data as *mut u32) = copy.as_mut_ptr() as u32;
        (*(this as *mut Object)).locked = Some((p, copy));
    } else {
        *(data as *mut u32) = p as u32;
    }
    r
}

unsafe extern "system" fn play(this: u32, reserved: u32, priority: u32, flags: u32) -> i32 {
    call!(this, 12, (u32, u32, u32), (reserved, priority, flags))
}

unsafe extern "system" fn set_current_position(this: u32, at: u32) -> i32 {
    call!(this, 13, (u32), (at))
}

unsafe extern "system" fn set_volume(this: u32, volume: i32) -> i32 {
    call!(this, 15, (i32), (volume))
}

unsafe extern "system" fn set_pan(this: u32, pan: i32) -> i32 {
    call!(this, 16, (i32), (pan))
}

unsafe extern "system" fn stop(this: u32) -> i32 {
    call!(this, 18, (), ())
}

unsafe extern "system" fn unlock(this: u32, data: u32, bytes: u32, _data2: u32, _bytes2: u32) -> i32 {
    let mut at = data as *mut c_void;
    if let Some((p, copy)) = (*(this as *mut Object)).locked.take() {
        core::ptr::copy_nonoverlapping(copy.as_ptr(), p as *mut u8, copy.len());
        at = p;
    }
    call!(this, 19, (*mut c_void, u32, *mut c_void, u32), (at, bytes, core::ptr::null_mut(), 0))
}

/// The two method tables (the device's, a buffer's).
fn tables() -> (u32, u32) {
    static TABLES: OnceLock<(Vec<u32>, Vec<u32>)> = OnceLock::new();
    let t = TABLES.get_or_init(|| {
        let table = |n: usize, used: &[(usize, usize)]| {
            let mut v = vec![unused as *const () as u32; n];
            for &(k, f) in used {
                v[k] = f as u32;
            }
            v
        };
        (table(11, &[(2, release as *const () as usize), (3, create_sound_buffer as *const () as usize), (6, set_cooperative_level as *const () as usize)]),
         table(21, &[(2, release as *const () as usize), (9, get_status as *const () as usize), (11, lock as *const () as usize), (12, play as *const () as usize),
             (13, set_current_position as *const () as usize), (15, set_volume as *const () as usize), (16, set_pan as *const () as usize), (18, stop as *const () as usize),
             (19, unlock as *const () as usize)]))
    });
    (t.0.as_ptr() as u32, t.1.as_ptr() as u32)
}
