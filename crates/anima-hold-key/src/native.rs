#![expect(
    unsafe_code,
    reason = "the keys of the whole computer have narrow native C interfaces"
)]

use std::{
    cell::RefCell,
    collections::HashMap,
    ffi::c_void,
    marker::PhantomData,
    rc::Rc,
    sync::atomic::{AtomicU32, Ordering},
};

use crate::{HoldError, Key, Press};

type Told = extern "C" fn(u32, u32);

unsafe extern "C" {
    fn anima_key_take(key: u32, code: u32, option: bool, each: Told) -> *mut c_void;
    fn anima_key_give_back(taken: *mut c_void);
    fn anima_right_command_watch(key: u32, each: Told) -> *mut c_void;
    fn anima_right_command_leave(watching: *mut c_void);
    fn anima_accessibility_allowed() -> bool;
}

type Each = Rc<dyn Fn(Press)>;

thread_local! {
    /// The keys that the main thread holds. macOS gives each press on that thread.
    static KEYS: RefCell<HashMap<u32, Each>> = RefCell::new(HashMap::new());
}

extern "C" fn told(key: u32, press: u32) {
    let press = match press {
        0 => Press::Down,
        1 => Press::Up,
        _ => Press::Abandoned,
    };
    // The borrow ends before the call, which can give the key back.
    let each = KEYS.with_borrow(|keys| keys.get(&key).cloned());
    if let Some(each) = each {
        each(press);
    }
}

/// A key that Anima has now. Dropping it gives it back to the other applications.
pub struct Held {
    number: u32,
    taken: *mut c_void,
    key: Key,
    /// It stays on the main thread.
    _here: PhantomData<Rc<()>>,
}

/// Takes `key` in the whole computer. Only the main thread may call it.
///
/// # Errors
/// [`HoldError`] when a different application has the key, or macOS does not permit it.
pub fn hold(key: Key, each: impl Fn(Press) + 'static) -> Result<Held, HoldError> {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    // The virtual key codes of macOS.
    let taken = match key {
        Key::RightCommand if !accessibility_allowed() => return Err(HoldError::NotAllowed),
        // SAFETY: on the main thread, and `told` is valid for the life of the program.
        Key::RightCommand => unsafe { anima_right_command_watch(number, told) },
        Key::OptionSpace => take(number, 49, true),
        Key::F5 => take(number, 96, false),
        Key::Escape => take(number, 53, false),
    };
    if taken.is_null() {
        return Err(HoldError::Taken);
    }
    KEYS.with_borrow_mut(|keys| keys.insert(number, Rc::new(each)));
    Ok(Held {
        number,
        taken,
        key,
        _here: PhantomData,
    })
}

fn take(number: u32, code: u32, option: bool) -> *mut c_void {
    // SAFETY: on the main thread, and `told` is valid for the life of the program.
    unsafe { anima_key_take(number, code, option, told) }
}

/// Whether the person allowed this application in Accessibility. macOS shows nothing.
#[must_use]
pub fn accessibility_allowed() -> bool {
    // SAFETY: takes nothing and only reads the state of macOS.
    unsafe { anima_accessibility_allowed() }
}

impl Drop for Held {
    fn drop(&mut self) {
        KEYS.with_borrow_mut(|keys| keys.remove(&self.number));
        // SAFETY: `taken` comes from the matching call of `hold`, and is given back once.
        unsafe {
            if self.key == Key::RightCommand {
                anima_right_command_leave(self.taken);
            } else {
                anima_key_give_back(self.taken);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{HoldError, Key, hold};

    #[test]
    fn a_key_in_use_is_refused_and_free_again_after_it_is_given_back() {
        // F5 is not used by the tests' computer in general; a person who uses it sees one refusal and no other effect.
        let Ok(first) = hold(Key::F5, |_| {}) else {
            return;
        };
        assert_eq!(hold(Key::F5, |_| {}).err(), Some(HoldError::Taken));
        drop(first);
        assert!(hold(Key::F5, |_| {}).is_ok());
    }
}
