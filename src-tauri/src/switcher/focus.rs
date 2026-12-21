//! Is the caret in a text field? (G2.4)
//!
//! Asked on a worker thread and cached, never from the tap: an Accessibility call waits on
//! the other app, and the tap must not wait on anything (decision #63). The answer only
//! gates auto-fixes; the convert key works wherever the user presses it.

use objc2_application_services::{AXError, AXUIElement};
use objc2_core_foundation::{CFRetained, CFString, CFType};
use std::ptr::NonNull;

/// One app gets this long to answer, so a hung app can't hold the cache back.
const TIMEOUT_S: f32 = 0.05;

const TEXT_ROLES: &[&str] = &["AXTextField", "AXTextArea", "AXComboBox", "AXSearchField"];

fn attr(el: &AXUIElement, name: &str) -> Option<CFRetained<CFType>> {
    let key = CFString::from_str(name);
    let mut out: *const CFType = std::ptr::null();
    let err = unsafe { el.copy_attribute_value(&key, NonNull::from(&mut out)) };
    if err != AXError::Success {
        return None;
    }
    NonNull::new(out as *mut CFType).map(|p| unsafe { CFRetained::from_raw(p) })
}

fn string(v: &CFType) -> Option<String> {
    v.downcast_ref::<CFString>().map(|s| s.to_string())
}

/// `Some(true)` for a text field, `Some(false)` for something else, `None` when the app
/// names no focused element at all (Telegram did, in D1). With the role, for the log.
pub fn focus_is_text() -> (Option<bool>, String) {
    let system = unsafe { AXUIElement::new_system_wide() };
    unsafe { system.set_messaging_timeout(TIMEOUT_S) };
    let Some(focused) = attr(&system, "AXFocusedUIElement") else { return (None, String::new()) };
    let Some(el) = focused.downcast_ref::<AXUIElement>() else { return (None, String::new()) };
    unsafe { el.set_messaging_timeout(TIMEOUT_S) };
    let role = attr(el, "AXRole").and_then(|r| string(&r)).unwrap_or_default();
    let subrole = attr(el, "AXSubrole").and_then(|r| string(&r)).unwrap_or_default();
    if TEXT_ROLES.contains(&role.as_str()) || TEXT_ROLES.contains(&subrole.as_str()) {
        return (Some(true), role);
    }
    // Web content: an editable element inside the page says so through its ancestor.
    if attr(el, "AXEditableAncestor").is_some() {
        return (Some(true), role);
    }
    // A settable AXValue would catch more, but sliders, checkboxes and pop-ups have one too,
    // and a wrong "yes" here is bug 1 again. Unknown roles are a miss, never a wrong fix.
    (Some(false), role)
}
