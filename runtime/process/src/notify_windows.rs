// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `app.notify` on Windows (spec 14.30, decision XXXX): a toast, through
//! WinRT's `ToastNotificationManager`, called by hand. `windows-sys` has
//! no WinRT, so `combase.dll`'s six functions are declared here, and each
//! object's methods are reached by their place in its interface's table:
//! after `IInspectable`'s six (`QueryInterface`, `AddRef`, `Release`,
//! `GetIids`, `GetRuntimeClassName`, `GetTrustLevel`), an interface's
//! first method is at 6. Every call is in `unsafe`, with its `SAFETY:`
//! comment. Never called by a test: it would show a real toast.
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::ptr::{null, null_mut};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
    RegCreateKeyExW, RegSetValueExW,
};
use windows_sys::core::{GUID, HRESULT, HSTRING, IUnknown_Vtbl};

type Raw = *mut c_void;
/// A method taking one argument: `LoadXml(xml)`, `Show(toast)`.
type Call = unsafe extern "system" fn(Raw, Raw) -> HRESULT;
/// A method taking one argument and giving an object:
/// `CreateToastNotifierWithId(id)`, `CreateToastNotification(xml)`.
type Make = unsafe extern "system" fn(Raw, Raw, *mut Raw) -> HRESULT;

#[link(name = "combase.dll", kind = "raw-dylib", modifiers = "+verbatim")]
unsafe extern "system" {
    fn RoInitialize(kind: i32) -> HRESULT;
    fn RoUninitialize();
    fn RoActivateInstance(class: HSTRING, instance: *mut Raw) -> HRESULT;
    fn RoGetActivationFactory(class: HSTRING, iid: *const GUID, factory: *mut Raw) -> HRESULT;
    fn WindowsCreateString(text: *const u16, length: u32, string: *mut HSTRING) -> HRESULT;
    fn WindowsDeleteString(string: HSTRING) -> HRESULT;
}

/// `RO_INIT_MULTITHREADED`.
const MULTITHREADED: i32 = 1;

// The interfaces used, by their ids (`Windows.Data.Xml.Dom` and
// `Windows.UI.Notifications`), each with the place of the one method
// called on it.
/// `IXmlDocumentIO`: `LoadXml` at 6.
const XML_DOCUMENT_IO: GUID = GUID::from_u128(0x6cd0e74e_ee65_4489_9ebf_ca43e87ba637);
const LOAD_XML: usize = 6;
/// `IXmlDocument`, the one a toast is made from.
const XML_DOCUMENT: GUID = GUID::from_u128(0xf7f3a506_1e87_42d6_bcfb_b8c809fa5494);
/// `IToastNotificationManagerStatics`: `CreateToastNotifier` at 6,
/// `CreateToastNotifierWithId` at 7.
const MANAGER: GUID = GUID::from_u128(0x50ac103f_d235_4598_bbef_98fe4d1a3ad4);
const NOTIFIER_WITH_ID: usize = 7;
/// `IToastNotificationFactory`: `CreateToastNotification` at 6.
const TOAST_FACTORY: GUID = GUID::from_u128(0x04124b20_82c6_4229_b109_fd9ed4662b53);
const CREATE_TOAST: usize = 6;
/// `IToastNotifier`: `Show` at 6.
const SHOW: usize = 6;

/// Shows the toast `xml` under the id `app`, registered with the name
/// `name`, from a thread of its own, which starts WinRT for itself: the
/// caller's thread may have COM started another way.
pub(super) fn show(app: &str, name: &str, xml: &str) -> Result<(), String> {
    let (app, name, xml) = (app.to_string(), name.to_string(), xml.to_string());
    let thread = std::thread::Builder::new()
        .name("kavach-notify".into())
        .spawn(move || on_own_thread(&app, &name, &xml))
        .map_err(|e| format!("no thread to show the notification: {e}"))?;
    thread
        .join()
        .unwrap_or_else(|_| Err("showing the notification stopped".to_string()))
}

fn on_own_thread(app: &str, name: &str, xml: &str) -> Result<(), String> {
    register(app, name);
    // SAFETY: the call takes its kind by value; this thread is new, so
    // WinRT isn't started on it another way.
    let started = unsafe { RoInitialize(MULTITHREADED) };
    if started < 0 {
        return Err(failed("start WinRT", started));
    }
    // Every object is let go inside `toast`, before WinRT ends.
    let shown = toast(app, xml);
    // SAFETY: matches the `RoInitialize` above, on the same thread.
    unsafe { RoUninitialize() };
    shown
}

/// Makes the toast and shows it.
fn toast(app: &str, xml: &str) -> Result<(), String> {
    let doc = Object::activate("Windows.Data.Xml.Dom.XmlDocument")?;
    let io = doc.cast(&XML_DOCUMENT_IO)?;
    let text = Text::new(xml)?;
    check(io.call(LOAD_XML, text.0), "read the notification")?;
    let doc = doc.cast(&XML_DOCUMENT)?;
    let manager = Object::factory(
        "Windows.UI.Notifications.ToastNotificationManager",
        &MANAGER,
    )?;
    let id = Text::new(app)?;
    let notifier = manager.make(NOTIFIER_WITH_ID, id.0)?;
    let maker = Object::factory("Windows.UI.Notifications.ToastNotification", &TOAST_FACTORY)?;
    let toast = maker.make(CREATE_TOAST, doc.0)?;
    check(notifier.call(SHOW, toast.0), "show the notification")
}

/// Registers id `app` with the name `name` for this user, once a run:
/// Windows shows a program's toasts only under an id it knows. A failure
/// is left to `Show`, which then shows nothing.
fn register(app: &str, name: &str) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        let key = wide(&format!(r"Software\Classes\AppUserModelId\{app}"));
        let mut opened: HKEY = null_mut();
        // SAFETY: `key` is UTF-16 ended by a 0 and lives across the call;
        // the nulls are no class, no security and no disposition asked
        // for; `opened` is written with the key, which is closed below.
        let made = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                0,
                null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                null(),
                &mut opened,
                null_mut(),
            )
        };
        if made != 0 {
            return;
        }
        let field = wide("DisplayName");
        let value = wide(name);
        // SAFETY: `opened` is the key just made, open for setting values;
        // `field` and `value` are UTF-16 ended by a 0, and the size given
        // is `value`'s in bytes, its 0 counted, as `REG_SZ` asks.
        unsafe {
            RegSetValueExW(
                opened,
                field.as_ptr(),
                0,
                REG_SZ,
                value.as_ptr().cast(),
                (value.len() * 2) as u32,
            );
            RegCloseKey(opened);
        }
    });
}

/// `text` as UTF-16 ended by a 0.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// What went wrong, with the system's code.
fn failed(what: &str, code: HRESULT) -> String {
    format!("Windows couldn't {what} (error 0x{:08X})", code as u32)
}

fn check(code: HRESULT, what: &str) -> Result<(), String> {
    if code < 0 {
        Err(failed(what, code))
    } else {
        Ok(())
    }
}

/// A WinRT string, deleted when dropped.
struct Text(HSTRING);

impl Text {
    fn new(text: &str) -> Result<Text, String> {
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut made: HSTRING = null_mut();
        // SAFETY: `units` holds `units.len()` UTF-16 units and lives
        // across the call, which copies them into `made`.
        let code = unsafe { WindowsCreateString(units.as_ptr(), units.len() as u32, &mut made) };
        check(code, "hold the notification's text")?;
        Ok(Text(made))
    }
}

impl Drop for Text {
    fn drop(&mut self) {
        // SAFETY: the string was made by `WindowsCreateString` and is
        // deleted once; a null one (empty text) is allowed.
        unsafe { WindowsDeleteString(self.0) };
    }
}

/// A WinRT object this code holds one reference to, let go when dropped.
struct Object(Raw);

impl Object {
    /// A new object of runtime class `class`.
    fn activate(class: &str) -> Result<Object, String> {
        let name = Text::new(class)?;
        let mut made: Raw = null_mut();
        // SAFETY: `name` is a live WinRT string; `made` is written with
        // an object holding one reference, which `Object` lets go.
        let code = unsafe { RoActivateInstance(name.0, &mut made) };
        Object::held(code, made, class)
    }

    /// Runtime class `class`'s factory, as interface `iid`.
    fn factory(class: &str, iid: &GUID) -> Result<Object, String> {
        let name = Text::new(class)?;
        let mut made: Raw = null_mut();
        // SAFETY: `name` is a live WinRT string and `iid` a live id;
        // `made` is written with the factory holding one reference.
        let code = unsafe { RoGetActivationFactory(name.0, iid, &mut made) };
        Object::held(code, made, class)
    }

    fn held(code: HRESULT, made: Raw, what: &str) -> Result<Object, String> {
        check(code, &format!("make {what}"))?;
        if made.is_null() {
            return Err(failed(&format!("make {what}"), code));
        }
        Ok(Object(made))
    }

    /// The method at `place` in this object's table, as type `F`.
    ///
    /// # Safety
    /// The object's interface must have a method of type `F` at `place`.
    unsafe fn method<F: Copy>(&self, place: usize) -> F {
        // SAFETY: a live COM object starts with a pointer to its table of
        // methods, each a pointer, and the caller names one that exists
        // with type `F`, the size of a pointer.
        unsafe { *(*(self.0 as *const *const F)).add(place) }
    }

    /// The same object as interface `iid`.
    fn cast(&self, iid: &GUID) -> Result<Object, String> {
        let mut made: Raw = null_mut();
        // SAFETY: every COM object's table starts with `IUnknown`'s;
        // `QueryInterface` writes `made` with one reference.
        let code = unsafe {
            let table = *(self.0 as *const *const IUnknown_Vtbl);
            ((*table).QueryInterface)(self.0, iid, &mut made)
        };
        Object::held(code, made, "an interface")
    }

    /// Calls the one-argument method at `place`.
    fn call(&self, place: usize, arg: Raw) -> HRESULT {
        // SAFETY: called only with the places above, of methods taking
        // one argument (`LoadXml`, `Show`), given a live string or object.
        unsafe { self.method::<Call>(place)(self.0, arg) }
    }

    /// Calls the method at `place` that makes an object from one argument.
    fn make(&self, place: usize, arg: Raw) -> Result<Object, String> {
        let mut made: Raw = null_mut();
        // SAFETY: called only with the places above, of methods taking
        // one argument and writing an object holding one reference
        // (`CreateToastNotifierWithId`, `CreateToastNotification`).
        let code = unsafe { self.method::<Make>(place)(self.0, arg, &mut made) };
        Object::held(code, made, "the notification")
    }
}

impl Drop for Object {
    fn drop(&mut self) {
        // SAFETY: this code holds one reference to the object, let go
        // once here through `IUnknown`'s `Release`.
        unsafe {
            let table = *(self.0 as *const *const IUnknown_Vtbl);
            ((*table).Release)(self.0);
        }
    }
}
