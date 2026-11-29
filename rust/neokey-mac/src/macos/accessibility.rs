use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::Arc;
use std::thread::{self, Thread};

use objc2_application_services::{
    kAXTrustedCheckOptionPrompt, AXError, AXIsProcessTrusted, AXIsProcessTrustedWithOptions,
    AXUIElement, AXValue, AXValueType,
};
use objc2_core_foundation::{CFBoolean, CFDictionary, CFRange, CFRetained, CFString, CFType};

const TIMEOUT: f32 = 0.08;
// Off the tap thread a slow answer costs nothing, so the probe can wait for one.
const PROBE_TIMEOUT: f32 = 1.0;
const MAX_FIELD_LENGTH: isize = 65536;

pub fn prompt_for_permission() {
    // This dictionary contains the Accessibility prompt key and its documented Boolean value.
    unsafe {
        let options =
            CFDictionary::from_slices(&[kAXTrustedCheckOptionPrompt], &[CFBoolean::new(true)]);
        AXIsProcessTrustedWithOptions(Some(options.as_opaque()));
    }
}

pub fn is_trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}

pub struct LauncherAccessibility {
    focused: CFRetained<CFString>,
    value: CFRetained<CFString>,
    selection: CFRetained<CFString>,
}

impl LauncherAccessibility {
    pub fn new() -> Self {
        // The AX attribute constants are C string macros in AXAttributeConstants.h.
        Self {
            focused: CFString::from_str("AXFocusedUIElement"),
            value: CFString::from_str("AXValue"),
            selection: CFString::from_str("AXSelectedTextRange"),
        }
    }

    pub fn focused_element(&self) -> Option<(CFRetained<AXUIElement>, i32)> {
        // Non-activating panels can own focus while Quartz reports the underlying app's PID.
        let system = unsafe { AXUIElement::new_system_wide() };
        if unsafe { system.set_messaging_timeout(TIMEOUT) } != AXError::Success {
            return None;
        }
        let focused = attribute(&system, &self.focused)
            .ok()?
            .downcast::<AXUIElement>()
            .ok()?;
        let mut pid = 0;
        if unsafe { focused.pid(NonNull::from(&mut pid)) } != AXError::Success || pid <= 0 {
            return None;
        }
        Some((focused, pid))
    }

    pub fn replace(&self, focused: &AXUIElement, delete: usize, replacement: &[u16]) -> bool {
        self.try_replace(focused, delete, replacement).is_some()
    }

    fn try_replace(&self, focused: &AXUIElement, delete: usize, replacement: &[u16]) -> Option<()> {
        if unsafe { focused.set_messaging_timeout(TIMEOUT) } != AXError::Success {
            return None;
        }
        let value = attribute(focused, &self.value)
            .ok()?
            .downcast::<CFString>()
            .ok()?;
        let range = attribute(focused, &self.selection)
            .ok()?
            .downcast::<AXValue>()
            .ok()?;
        let mut selection = CFRange {
            location: 0,
            length: 0,
        };
        if !unsafe { range.value(AXValueType::CFRange, NonNull::from(&mut selection).cast()) } {
            return None;
        }

        let length = value.length();
        if !(0..=MAX_FIELD_LENGTH).contains(&length) {
            return None;
        }
        let mut units = vec![0; length as usize];
        // The input and output buffer lengths match the full CFString range in UTF-16 units.
        unsafe {
            value.characters(
                CFRange {
                    location: 0,
                    length,
                },
                units.as_mut_ptr(),
            )
        };
        let caret = replace_units(&mut units, selection, delete, replacement)?;
        let updated =
            unsafe { CFString::with_characters(None, units.as_ptr(), units.len() as isize) }?;
        let caret_value =
            unsafe { AXValue::new(AXValueType::CFRange, NonNull::from(&caret).cast()) }?;
        if unsafe { focused.set_attribute_value(&self.value, updated.as_ref()) } != AXError::Success
        {
            return None;
        }
        // The value is already committed. A failed caret write must not trigger a second edit.
        let _ = unsafe { focused.set_attribute_value(&self.selection, caret_value.as_ref()) };
        Some(())
    }
}

/// Finds the process that owns keyboard focus on a background thread.
///
/// Launchers such as Spotlight on macOS 26+ receive key events that carry the previous
/// app's PID, so the tap only learns that a launcher has focus by asking Accessibility.
/// A launcher that has just opened can take longer than `TIMEOUT` to answer that first
/// query. The tap asks the probe after anything that can move focus, so the answer is
/// ready before the first edit of the word needs it.
pub struct FocusProbe {
    shared: Arc<ProbeShared>,
    worker: Option<Thread>,
}

struct ProbeShared {
    requested: AtomicBool,
    pid: AtomicI32,
}

impl FocusProbe {
    pub fn new() -> Self {
        let shared = Arc::new(ProbeShared {
            requested: AtomicBool::new(false),
            pid: AtomicI32::new(0),
        });
        let worker = {
            let shared = shared.clone();
            thread::Builder::new()
                .name("neokey-focus-probe".into())
                .spawn(move || {
                    let key = CFString::from_str("AXFocusedUIElement");
                    loop {
                        thread::park();
                        while shared.requested.swap(false, Ordering::AcqRel) {
                            let pid = focused_pid(&key, PROBE_TIMEOUT).unwrap_or(0);
                            // A newer request makes this answer stale.
                            if !shared.requested.load(Ordering::Acquire) {
                                shared.pid.store(pid, Ordering::Release);
                            }
                        }
                    }
                })
                .ok()
                .map(|handle| handle.thread().clone())
        };
        Self { shared, worker }
    }

    /// Forgets the last answer and asks again.
    pub fn request(&self) {
        let Some(worker) = &self.worker else {
            return;
        };
        self.shared.pid.store(0, Ordering::Release);
        self.shared.requested.store(true, Ordering::Release);
        worker.unpark();
    }

    /// The PID that owned keyboard focus at the last answered request.
    pub fn pid(&self) -> Option<i32> {
        Some(self.shared.pid.load(Ordering::Acquire)).filter(|pid| *pid > 0)
    }
}

fn focused_pid(key: &CFString, timeout: f32) -> Option<i32> {
    let system = unsafe { AXUIElement::new_system_wide() };
    if unsafe { system.set_messaging_timeout(timeout) } != AXError::Success {
        return None;
    }
    let focused = attribute(&system, key)
        .ok()?
        .downcast::<AXUIElement>()
        .ok()?;
    let mut pid = 0;
    if unsafe { focused.pid(NonNull::from(&mut pid)) } != AXError::Success {
        return None;
    }
    Some(pid)
}

fn attribute(element: &AXUIElement, key: &CFString) -> Result<CFRetained<CFType>, AXError> {
    let mut value = ptr::null();
    let status = unsafe { element.copy_attribute_value(key, NonNull::from(&mut value)) };
    // The Copy rule gives us ownership of any returned object.
    let value = NonNull::new(value.cast_mut()).map(|value| unsafe { CFRetained::from_raw(value) });
    match (status, value) {
        (AXError::Success, Some(value)) => Ok(value),
        (AXError::Success, None) => Err(AXError::NoValue),
        (status, _) => Err(status),
    }
}

fn replace_units(
    value: &mut Vec<u16>,
    selection: CFRange,
    delete: usize,
    replacement: &[u16],
) -> Option<CFRange> {
    let caret = usize::try_from(selection.location).ok()?;
    let end = caret.checked_add(usize::try_from(selection.length).ok()?)?;
    let start = caret.checked_sub(delete)?;
    if end > value.len() {
        return None;
    }
    // Reject stale ranges that would split an existing surrogate pair.
    if [start, caret, end].into_iter().any(|index| {
        index > 0
            && value
                .get(index)
                .is_some_and(|unit| (0xdc00..=0xdfff).contains(unit))
            && (0xd800..=0xdbff).contains(&value[index - 1])
    }) {
        return None;
    }
    value.splice(start..end, replacement.iter().copied());
    Some(CFRange {
        location: (start + replacement.len()) as isize,
        length: 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_a_composed_vowel_and_selection_at_a_utf16_caret() {
        let mut value: Vec<_> = "😀o\u{0302}xy!".encode_utf16().collect();
        let caret = replace_units(
            &mut value,
            CFRange {
                location: 4,
                length: 2,
            },
            2,
            &[0x1ed3],
        )
        .unwrap();
        assert_eq!(String::from_utf16(&value).unwrap(), "😀ồ!");
        assert_eq!((caret.location, caret.length), (3, 0));
    }

    #[test]
    fn keeps_text_after_a_caret_in_the_middle() {
        let mut value: Vec<_> = "ob".encode_utf16().collect();
        let range = CFRange {
            location: 1,
            length: 0,
        };
        let caret = replace_units(&mut value, range, 1, &[0x00f4]).unwrap();
        assert_eq!(String::from_utf16(&value).unwrap(), "ôb");
        assert_eq!((caret.location, caret.length), (1, 0));
    }

    #[test]
    fn refuses_to_delete_past_the_start() {
        let mut value: Vec<_> = "o".encode_utf16().collect();
        let range = CFRange {
            location: 1,
            length: 0,
        };
        assert!(replace_units(&mut value, range, 2, &[0x1ed3]).is_none());
        assert_eq!(String::from_utf16(&value).unwrap(), "o");
    }

    #[test]
    fn refuses_a_range_that_splits_a_surrogate_pair() {
        let mut value: Vec<_> = "😀".encode_utf16().collect();
        assert!(replace_units(
            &mut value,
            CFRange {
                location: 2,
                length: 0
            },
            1,
            &[97]
        )
        .is_none());
        assert_eq!(String::from_utf16(&value).unwrap(), "😀");
    }
}
